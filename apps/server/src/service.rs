//! Every action cameo-pi offers, in one place (spec §5): the web interface, the protocol and MCP
//! all call these, so they share one validated path and one state.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use cameo_pi_core::cutter::{
    Actor, Answer, Finished, JobRef, Kind, Refusal, ReplaceTurn, StartAction, StartRequest,
};
use cameo_pi_core::library::{
    HistoryEntry, JobDetails, Library, LibraryError, Listing, REVISION_SCHEMA, RevisionFiles,
    RevisionMeta,
};
use cameo_pi_core::runnable::Runnable;
use cameo_pi_core::validate;
use cameo_pi_core::worker::{Shared, lock};
use cutcraft_device::gpgl::CAMEO_1;
use cutcraft_job::{MachineProfile, ProjectFile};
use cutcraft_path::CutPlan;
use cutcraft_sim::{Media, Simulator};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::keys::Keys;
use crate::users::Users;

/// An error a client sees: an HTTP status, a stable code, and a plain message.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ApiError {
    #[serde(skip)]
    pub status: u16,
    pub error: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<Value>,
}

impl ApiError {
    pub fn new(status: u16, error: &str, message: impl Into<String>) -> Self {
        Self {
            status,
            error: error.into(),
            message: message.into(),
            detail: None,
        }
    }
    pub fn not_found() -> Self {
        Self::new(404, "not-found", "Not found.")
    }
    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::new(400, "bad-request", message)
    }
}

impl From<Refusal> for ApiError {
    fn from(refusal: Refusal) -> Self {
        let message = refusal.message();
        let detail = serde_json::to_value(&refusal).ok();
        let code = detail
            .as_ref()
            .and_then(|d| d.get("refusal"))
            .and_then(|c| c.as_str())
            .unwrap_or("refused")
            .to_owned();
        Self {
            status: 409,
            error: code,
            message,
            detail,
        }
    }
}

impl From<LibraryError> for ApiError {
    fn from(error: LibraryError) -> Self {
        let message = error.to_string();
        match error {
            LibraryError::NotFound => Self::new(404, "not-found", message),
            LibraryError::BadName(_) => Self::new(400, "bad-name", message),
            LibraryError::Exists => Self::new(409, "exists", message),
            LibraryError::FolderNotEmpty => Self::new(409, "folder-not-empty", message),
            LibraryError::IntoItself => Self::new(409, "into-itself", message),
            LibraryError::Conflict(current) => Self {
                status: 409,
                error: "conflict".into(),
                message,
                detail: serde_json::to_value(&*current).ok(),
            },
            LibraryError::Io(_) => Self::new(500, "storage", message),
        }
    }
}

pub type Result<T> = std::result::Result<T, ApiError>;

/// One cutter the server knows.
pub struct CutterEntry {
    pub id: String,
    pub shared: Shared,
    /// Set for the practice cutter, so its virtual mat can be loaded from the web interface.
    pub simulator: Option<Simulator>,
}

/// A Start, as a client sends it (spec §9.2).
#[derive(Debug, Deserialize)]
pub struct StartBody {
    /// The `boot` of the state the page showed.
    pub boot: String,
    pub kind: Kind,
    pub turn: Option<String>,
    pub job_id: String,
    pub revision: u32,
    pub generation: u64,
    pub action_epoch: u64,
    pub key: String,
}

/// An upload, after the HTTP layer has read its parts.
pub struct Upload {
    pub folder: Vec<String>,
    pub name: String,
    /// Set to publish a new revision of an existing job instead of a new job.
    pub job_id: Option<String>,
    pub planner: String,
    pub project: Vec<u8>,
    pub plan: Vec<u8>,
    pub key: String,
}

/// An upload key's state: being validated now, or done with its result.
enum UploadKey {
    InFlight(String),
    Done(String, JobDetails),
}

pub struct Service {
    pub boot: String,
    _authority: std::fs::File,
    queues: crate::queues::Store,
    /// Shared by every Start path; the updater closes admission before draining.
    pub updates: cameo_pi_core::update::UpdateGate,
    pub library: Library,
    pub(crate) journal: Arc<cameo_pi_core::journal::Journal>,
    pub(crate) copies: crate::copies::Store,
    pub cutters: Vec<CutterEntry>,
    pub keys: Keys,
    pub users: Users,
    staging: PathBuf,
    /// Upload idempotency keys (spec §9.1).
    uploads: Mutex<HashMap<String, UploadKey>>,
    upload_done: std::sync::Condvar,
    /// The Pi's own description of the cutter: bounds and pacing never come from uploads.
    pub machine: MachineProfile,
    /// Held while a job's current revision is read and acted on, and while a new revision is
    /// published and handed to the cutters, so no turn is left holding a superseded revision.
    pub(crate) revisions: Mutex<()>,
    /// The backup's progress and a fetched restore waiting for Replace (spec §15).
    pub(crate) backup: crate::backups::Shared,
    /// The Pi's private state folder (`data/private`): the scheduled backup's key lives there.
    pub(crate) private: PathBuf,
    /// Each person's private area lives here (`data/people`, spec §6).
    pub(crate) people: PathBuf,
    /// The household's material and mat lists (`data/catalog`, spec §8).
    pub(crate) lists: PathBuf,
}

fn update_waiting() -> ApiError {
    ApiError::new(
        409,
        "update-waiting",
        "An update is waiting. Queued cuts will wait until it finishes.",
    )
}

fn job_ref(id: &str, revision: u32) -> JobRef {
    JobRef {
        job_id: id.to_owned(),
        revision,
    }
}

impl Service {
    pub fn new(boot: String, data: &Path, cutters: Vec<CutterEntry>) -> Result<Self> {
        std::fs::create_dir_all(data.join("private"))
            .map_err(|e| ApiError::new(500, "storage", e.to_string()))?;
        let authority = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(data.join("private/authority.lock"))
            .map_err(|e| ApiError::new(500, "storage", e.to_string()))?;
        authority.try_lock().map_err(|_| {
            ApiError::new(
                503,
                "authority-in-use",
                "Another server already owns this data directory.",
            )
        })?;
        let queues = crate::queues::Store::open(data.join("private/queues"))?;
        let library = Library::open(data)?;
        let keys = Keys::open(&data.join("private"))
            .map_err(|e| ApiError::new(500, "storage", e.to_string()))?;
        let users = Users::open(&data.join("private"))
            .map_err(|e| ApiError::new(500, "storage", e.to_string()))?;
        let (journal, records) =
            cameo_pi_core::journal::Journal::open(data.join("private/executions"))
                .map_err(|e| ApiError::new(500, "storage", e.to_string()))?;
        for record in &records {
            if let Some(entry) = cutters.iter().find(|c| c.id == record.cutter) {
                if record.start_refused {
                    lock(&entry.shared).remember_start_refusal(
                        record.key.clone(),
                        record.fingerprint.clone(),
                        record.execution.clone(),
                    );
                } else {
                    lock(&entry.shared).remember(
                        record.key.clone(),
                        record.fingerprint.clone(),
                        record.answer(),
                    );
                }
            }
        }
        let consumed: std::collections::HashSet<String> = records
            .iter()
            .filter(|record| {
                record.kind == "main"
                    && !record.start_refused
                    && record
                        .outcome
                        .as_ref()
                        .is_some_and(|ended| ended["ended"] != "not-run")
            })
            .map(|record| record.turn.clone())
            .collect();
        for entry in &cutters {
            if let Some(state) = queues.load(&entry.id)? {
                lock(&entry.shared)
                    .restore_queue(state, &consumed)
                    .map_err(|e| ApiError::new(500, "queue-recovery", e))?;
            }
        }
        for stop in journal
            .pending_stops()
            .map_err(|e| ApiError::new(500, "storage", e.to_string()))?
        {
            if journal
                .stop_already_completed(&stop.execution)
                .map_err(|e| ApiError::new(500, "storage", e.to_string()))?
            {
                journal
                    .confirm_stop(&stop)
                    .map_err(|e| ApiError::new(500, "storage", e.to_string()))?;
            } else if let Some(entry) = cutters.iter().find(|c| c.id == stop.cutter) {
                lock(&entry.shared).recover_stop(stop);
            }
        }
        Ok(Self {
            _authority: authority,
            queues,
            journal: Arc::new(journal),
            boot,
            updates: cameo_pi_core::update::UpdateGate::default(),
            library,
            copies: crate::copies::Store::open(data.join("private/cut-copies"))?,
            cutters,
            keys,
            users,
            staging: data.join(".staging").join("uploads"),
            uploads: Mutex::new(HashMap::new()),
            upload_done: std::sync::Condvar::new(),
            machine: MachineProfile::cameo_1(),
            revisions: Mutex::new(()),
            backup: Mutex::default(),
            private: data.join("private"),
            people: data.join("people"),
            lists: data.join("catalog"),
        })
    }

    pub fn cutter(&self, id: &str) -> Result<&CutterEntry> {
        self.cutters
            .iter()
            .find(|c| c.id == id)
            .ok_or_else(ApiError::not_found)
    }

    /// The same bounded private cut report for the browser and MCP. Never infer completion
    /// from the current activity or include request keys, source geometry or server paths.
    pub fn execution_history(&self, cutter: &str, principal: &str) -> Result<Value> {
        self.cutter(cutter)?;
        if principal.is_empty() {
            return Err(ApiError::new(401, "login", "Sign in first."));
        }
        let executions: Vec<_> = self
            .journal
            .recent(principal, cutter)
            .into_iter()
            .map(|record| {
                let outcome = record.outcome.as_ref();
                let ended = outcome.and_then(|v| v["ended"].as_str());
                let status = match ended {
                    Some("finished") => "Done",
                    Some("stopped") => "Stopped",
                    Some("interrupted") => "Interrupted",
                    Some("not-run") => "Refused",
                    _ => "Outcome pending",
                };
                // Driver/storage errors stay in the private journal. Even a short raw
                // error can contain a path, credentials or protocol bytes.
                let reason = match ended {
                    Some("stopped") => "The cut was stopped before completion.",
                    Some("interrupted") => {
                        "The cut was interrupted. Check the cutter and material before trying again."
                    }
                    Some("not-run") => {
                        "The cut could not start. Review the cutter status before trying again."
                    }
                    _ => "",
                };
                json!({"execution":record.execution,"cutter":record.cutter,"job_id":record.job_id,
                "revision":record.revision,"kind":record.kind,"started":record.started,
                "status":status,"reason":reason})
            })
            .collect();
        Ok(
            json!({"version":env!("CARGO_PKG_VERSION"),"cutter":cutter,"executions":executions,"limit":50}),
        )
    }

    /// A bounded support report built from an allowlist, never raw state or error strings.
    pub fn problem_report(&self, cutter: &str, principal: &str) -> Result<Value> {
        let mut report = self.execution_history(cutter, principal)?;
        let entry = self.cutter(cutter)?;
        let view = lock(&entry.shared).view();
        let engine_revision = include_str!("../../../Cargo.toml")
            .lines()
            .find(|line| line.starts_with("vectorcraft-engine ="))
            .and_then(|line| line.split("rev = \"").nth(1))
            .and_then(|rev| rev.split('"').next())
            .unwrap_or("unknown");
        report["schema"] = json!(1);
        report["engine"] = json!({"name":"VectorCraft", "revision":engine_revision});
        report["platform"] =
            json!({"os":std::env::consts::OS, "architecture":std::env::consts::ARCH});
        report["device"] = json!({"model":CAMEO_1.name,"simulated":entry.simulator.is_some(),
            "online":view.online,"activity":view.activity,"mat_loaded":view.mat_loaded,
            "mat_state":serde_json::to_value(view.mat).expect("mat serializes")["state"]});
        report["plan_reference"] = view
            .turn
            .as_ref()
            .filter(|turn| turn.actor.principal == principal)
            .map(|turn| {
                let plan = view.cutting.as_ref().unwrap_or(&turn.job);
                json!({"job_id":plan.job_id,"revision":plan.revision})
            })
            .unwrap_or(Value::Null);
        if let Some(records) = report["executions"].as_array_mut() {
            for record in records {
                // Driver/filesystem errors can contain local paths, device identifiers or
                // command text. The stable outcome is sufficient for the default report.
                if let Some(object) = record.as_object_mut() {
                    object.remove("reason");
                }
            }
        }
        report["omitted"] = json!([
            "artwork",
            "source text",
            "coordinates",
            "raw commands",
            "raw error messages",
            "server paths",
            "account names",
            "access keys"
        ]);
        Ok(report)
    }

    /// Every cutter's state, as the event stream and snapshots carry it.
    pub fn cutters_view(&self) -> Vec<Value> {
        self.cutters
            .iter()
            .map(|c| {
                json!({
                    "id": c.id,
                    "simulated": c.simulator.is_some(),
                    "view": lock(&c.shared).view(),
                })
            })
            .collect()
    }

    // --- Cutting -------------------------------------------------------------------------------

    /// Queues a job's current revision. `seen` is the revision the person was looking at: if
    /// the job has changed since, nothing is queued (spec §9.2).
    pub fn queue(
        &self,
        cutter: &str,
        job_id: &str,
        seen: Option<u32>,
        actor: Actor,
        key: &str,
    ) -> Result<Answer> {
        let entry = self.cutter(cutter)?;
        let _revisions = self.revisions.lock().unwrap_or_else(|p| p.into_inner());
        let replay = lock(&entry.shared).replay_queue(job_id, seen, key);
        if let Some(answer) = replay {
            let answer = answer?;
            self.persist_queue(cutter)?;
            return Ok(answer);
        }
        let current = if crate::copies::is_copy(job_id) {
            self.copies.get(job_id, 1)?.view.revision
        } else {
            self.library.details(job_id)?.current_revision
        };
        if seen.is_some_and(|r| r != current) {
            return Err(Refusal::StaleRevision.into());
        }
        let job = job_ref(job_id, current);
        let answer = lock(&entry.shared).queue_requested(job, actor, key, seen)?;
        self.persist_queue(cutter)?;
        Ok(answer)
    }

    /// Cancel an owned review without retiring its loaded material. Never starts motion.
    pub fn cancel_review(
        &self,
        cutter: &str,
        request: cameo_pi_core::cutter::CancelReview,
        actor: Actor,
        key: &str,
    ) -> Result<Answer> {
        let entry = self.cutter(cutter)?;
        let _revisions = self.revisions.lock().unwrap_or_else(|p| p.into_inner());
        let answer = lock(&entry.shared).cancel_review(&request, &actor, key)?;
        self.persist_queue(cutter)?;
        Ok(answer)
    }

    /// Exit an owned review under the same cutter lock used by Start. Queue changes
    /// elsewhere need not invalidate the person's navigation.
    pub fn leave_review(
        &self,
        selected: Option<&str>,
        job: Option<&str>,
        actor: &Actor,
        key: &str,
    ) -> Result<()> {
        let _revisions = self.revisions.lock().unwrap_or_else(|p| p.into_inner());
        let entries: Vec<_> = match selected {
            Some(id) => vec![self.cutter(id)?],
            None => self.cutters.iter().collect(),
        };
        let mut targets = Vec::new();
        for entry in entries {
            let view = lock(&entry.shared).view();
            if let Some(turn) = view.turn.filter(|t| t.actor.principal == actor.principal) {
                if view.execution.is_some() {
                    return Err(Refusal::StopFirst.into());
                }
                if !turn.review_cancelled && job.is_none_or(|id| id == turn.job.job_id) {
                    targets.push((entry, turn.id));
                }
            }
            for queued in view.queue {
                if queued.actor.principal == actor.principal
                    && job.is_none_or(|id| id == queued.job.job_id)
                {
                    targets.push((entry, queued.turn));
                }
            }
        }
        if targets.len() > 1 {
            return Err(ApiError::bad_request(
                "Choose the reviewed cutter and cut copy before leaving.",
            ));
        }
        if let Some((entry, turn)) = targets.pop() {
            let mut cutter = lock(&entry.shared);
            let request = cameo_pi_core::cutter::CancelReview {
                boot: cutter.boot().into(),
                turn,
                action_epoch: cutter.action_epoch(),
            };
            cutter.cancel_review(&request, actor, key)?;
            drop(cutter);
            self.persist_queue(&entry.id)?;
        } else if let Some(id) = selected {
            // Retry a previous in-memory cancellation whose persistence failed.
            self.persist_queue(id)?;
        }
        Ok(())
    }

    /// Update an owned idle cut copy without forgetting occupied material. Never starts motion.
    pub fn replace_cut(
        &self,
        cutter: &str,
        request: ReplaceTurn,
        actor: Actor,
        key: &str,
    ) -> Result<Answer> {
        let entry = self.cutter(cutter)?;
        let _revisions = self.revisions.lock().unwrap_or_else(|p| p.into_inner());
        let replay = lock(&entry.shared).replay_replacement(&request, &actor, key);
        if let Some(answer) = replay {
            let answer = answer?;
            self.persist_queue(cutter)?;
            return Ok(answer);
        }
        let old = self
            .copies
            .get(&request.previous.job_id, request.previous.revision)?;
        let new = self
            .copies
            .get(&request.next.job_id, request.next.revision)?;
        if !old.owned_by(&actor.principal) || !new.owned_by(&actor.principal) {
            return Err(ApiError::not_found());
        }
        let view = lock(&entry.shared).view();
        if view.turn.as_ref().is_some_and(|turn| turn.mat.is_some()) {
            let previous = old
                .project
                .project
                .sheets
                .first()
                .ok_or_else(ApiError::not_found)?;
            let next = new
                .project
                .project
                .sheets
                .first()
                .ok_or_else(ApiError::not_found)?;
            let a = previous.mat_profile();
            let b = next.mat_profile();
            if previous.mat != next.mat
                || previous.piece_mm != next.piece_mm
                || previous.piece_at_mm != next.piece_at_mm
                || a.outer_mm != b.outer_mm
                || a.sticky_mm != b.sticky_mm
                || a.cut_origin_mm != b.cut_origin_mm
                || a.class != b.class
            {
                return Err(ApiError::new(
                    409,
                    "fresh-load-required",
                    "The material or mat setup changed. Unload and load fresh material before preparing this cut.",
                ));
            }
        }
        // Validate the immutable plan and its digest before publishing the replacement.
        // Start will still validate the selected kind and its occupied-area clearance.
        self.plan_for_cut(
            entry,
            request.kind,
            &request.next.job_id,
            request.next.revision,
        )?;
        let answer = lock(&entry.shared).replace_turn(&request, &actor, key)?;
        self.persist_queue(cutter)?;
        Ok(answer)
    }

    /// The test cut or main cut for a stored revision, encoded for the cutter (spec §5.5).
    fn plan_for_cut(
        &self,
        entry: &CutterEntry,
        kind: Kind,
        job_id: &str,
        revision: u32,
    ) -> Result<(CutPlan, ProjectFile)> {
        let taken = lock(&entry.shared)
            .view()
            .turn
            .map(|t| t.taken)
            .unwrap_or_default();
        self.plan_in_areas(kind, job_id, revision, &taken, None)
    }

    fn plan_in_areas(
        &self,
        kind: Kind,
        job_id: &str,
        revision: u32,
        taken: &[[f64; 4]],
        active_area: Option<[f64; 4]>,
    ) -> Result<(CutPlan, ProjectFile)> {
        let (project, plan, digest) = if crate::copies::is_copy(job_id) {
            let stored = self.copies.get(job_id, revision)?;
            if stored.view.test_only {
                if kind == Kind::Main {
                    return Err(ApiError::new(
                        422,
                        "test-only",
                        "This copy is only reviewed for a test pattern. Prepare the design cut separately.",
                    ));
                }
                use sha2::Digest;
                let digest = format!(
                    "{:x}",
                    sha2::Sha256::digest(
                        serde_json::to_vec(&stored.plan).map_err(|e| ApiError::new(
                            500,
                            "storage",
                            e.to_string()
                        ))?
                    )
                );
                if digest != stored.view.digest {
                    return Err(ApiError::new(422, "damaged-copy", "The test copy changed."));
                }
                (stored.project, stored.plan, None)
            } else {
                (stored.project, stored.plan, Some(stored.view.digest))
            }
        } else {
            let project_path = self
                .library
                .revision_file(job_id, revision, "project.cutcraft")?;
            let plan_path = self.library.revision_file(job_id, revision, "plan.json")?;
            let project = ProjectFile::open(&project_path).map_err(ApiError::bad_request)?;
            let text = std::fs::read(&plan_path)
                .map_err(|e| ApiError::new(500, "storage", e.to_string()))?;
            let plan: CutPlan = serde_json::from_slice(&text)
                .map_err(|e| ApiError::new(500, "storage", e.to_string()))?;
            (project, plan, None)
        };
        // Pacing from the Pi's own profile, never the uploaded project's.
        let machine = &self.machine;
        if let Some(expected) = digest {
            let original = Runnable::new(&plan, &CAMEO_1, machine).map_err(|_| {
                ApiError::new(422, "damaged-copy", "The cut copy's plan is invalid.")
            })?;
            if original.digest != expected {
                return Err(ApiError::new(
                    422,
                    "damaged-copy",
                    "The cut copy no longer matches its validated plan.",
                ));
            }
        }
        let plan = match kind {
            Kind::Main => {
                if taken.iter().any(|area| plan.overlaps_art(*area)) {
                    return Err(ApiError::new(
                        409,
                        "test-overlap",
                        "The design overlaps an earlier test cut. Load fresh material before cutting.",
                    ));
                }
                plan
            }
            Kind::Test => {
                let at=active_area.map(|a| [a[0], a[1]]).or_else(||cutcraft_control::next_test_spot(&plan,taken)).ok_or_else(||ApiError::new(409,"no-room","There is no room left for a test cut on this material. Load fresh material."))?;
                cutcraft_path::test_cut_plan(&project.project, &plan.sheet, at)
                    .map_err(ApiError::bad_request)?
            }
        };
        Ok((plan, project))
    }
    fn runnable(
        &self,
        entry: &CutterEntry,
        kind: Kind,
        job_id: &str,
        revision: u32,
    ) -> Result<Runnable> {
        let (plan, _) = self.plan_for_cut(entry, kind, job_id, revision)?;
        let run = Runnable::new(&plan, &CAMEO_1, &self.machine).map_err(|problems| {
            let lines: Vec<String> = problems.iter().map(|d| d.message.clone()).collect();
            ApiError::bad_request(lines.join("; "))
        })?;
        Ok(run)
    }

    /// Preview the active immutable execution, or the idle turn's next reviewed pattern.
    /// This is read-only and cannot claim a cutter or load material.
    pub fn cut_preview(&self, cutter: &str, kind: Kind, owner: &str) -> Result<Value> {
        let entry = self.cutter(cutter)?;
        let (view, active_area) = {
            let cutter = lock(&entry.shared);
            (cutter.view(), cutter.active_test_area())
        };
        let turn = view
            .turn
            .ok_or_else(|| ApiError::bad_request("Nothing is prepared for this cutter."))?;
        let kind = view.kind.unwrap_or(kind);
        let job = view.cutting.as_ref().unwrap_or(&turn.job);
        let copy = if crate::copies::is_copy(&job.job_id) {
            let stored = self.copies.get(&job.job_id, job.revision)?;
            if !stored.owned_by(owner) {
                return Err(ApiError::not_found());
            }
            Some(stored.view)
        } else {
            None
        };
        if view.execution.is_some() && kind == Kind::Test && active_area.is_none() {
            return Err(ApiError::new(
                409,
                "preview-unavailable",
                "The running test area is unavailable. Check the cutter before continuing.",
            ));
        }
        // Read the executing area from the same cutter snapshot. An active preview never
        // chooses a new location, even if the placement algorithm changes.
        let (plan, project) =
            self.plan_in_areas(kind, &job.job_id, job.revision, &turn.taken, active_area)?;
        if lock(&entry.shared).action_epoch() != view.action_epoch {
            return Err(ApiError::new(
                409,
                "preview-changed",
                "The cutter changed while preparing its preview. Refreshing…",
            ));
        }
        let sheet = project
            .project
            .sheets
            .first()
            .ok_or_else(|| ApiError::bad_request("The cut has no sheet."))?;
        let profile = sheet.mat_profile();
        let origin = profile.cut_origin_mm;
        let encoded = cutcraft_device::gpgl::encode(&plan, &CAMEO_1).map_err(|problems| {
            ApiError::bad_request(
                problems
                    .iter()
                    .map(|d| d.message.clone())
                    .collect::<Vec<_>>()
                    .join("; "),
            )
        })?;
        let motion = cutcraft_web_protocol::CutMotion {
            units_per_mm: CAMEO_1.units_per_mm,
            passes: encoded
                .passes
                .into_iter()
                .map(|pass| cutcraft_web_protocol::MotionPass {
                    bytes: pass.bytes,
                    points: pass.points,
                })
                .collect(),
        };

        let strokes:Vec<_>=plan.operations.iter().map(|o|json!({"colour":o.colour.as_deref().unwrap_or("#235f5a"),"aid":o.kind.is_aid(),"points":o.points.iter().map(|p|[p[0]+origin[0],p[1]+origin[1]]).collect::<Vec<_>>()})).collect();
        Ok(
            json!({"copy":copy,"job":job,"execution":view.execution,"kind":kind,"sheet":{"piece_mm":sheet.piece_mm,"piece_at_mm":sheet.piece_at_mm},"turn":turn.id,"action_epoch":view.action_epoch,"generation":view.mat,"material":plan.material,"mirrored":plan.mirror,"steps":setup_steps(&plan),"occupied":turn.taken,
            "geometry":{"cutting_area_mm":plan.cutting_area_mm,"id":format!("{}-{}-{:?}",plan.plan_id,view.action_epoch,kind),"mat":{"outer_mm":profile.outer_mm,"sticky_mm":profile.sticky_mm,"origin_mm":origin,"grid_origin_mm":profile.grid_origin_mm,"rulers":profile.rulers,"approximate":profile.approximate},"sheet":strokes,"lines":[]},
            "estimate_s":plan.estimate_s,"motion":motion}),
        )
    }

    pub fn start(&self, cutter: &str, body: StartBody, actor: Actor) -> Result<Answer> {
        let entry = self.cutter(cutter)?;
        let _revisions = self.revisions.lock().unwrap_or_else(|p| p.into_inner());
        let action = StartAction {
            boot: body.boot.clone(),
            kind: body.kind,
            turn: body.turn.clone(),
            job: job_ref(&body.job_id, body.revision),
            generation: body.generation,
            action_epoch: body.action_epoch,
        };
        let replay = lock(&entry.shared).replay_start(&body.key, &action);
        if let Some(answer) = replay {
            return self.confirmed_start_result(answer);
        }
        if self.updates.waiting() {
            return Err(update_waiting());
        }
        // A page showing an older revision than the job's current one starts nothing (spec §9.2).
        let current = if crate::copies::is_copy(&body.job_id) {
            self.copies.get(&body.job_id, 1)?.view.revision
        } else {
            self.library.details(&body.job_id)?.current_revision
        };
        if current != body.revision {
            return Err(Refusal::StaleRevision.into());
        }
        let run = self.runnable(entry, body.kind, &body.job_id, body.revision)?;
        let request = StartRequest {
            boot: body.boot,
            kind: body.kind,
            turn: body.turn,
            job: job_ref(&body.job_id, body.revision),
            generation: body.generation,
            action_epoch: body.action_epoch,
            run: Arc::new(run),
            key: body.key,
            actor,
        };
        // Plan validation is outside the gate. Stop never takes it. Replays above remain
        // available during draining, because they cannot start another execution.
        let (answer, staged) = self
            .updates
            .admit_start(|| lock(&entry.shared).stage_start(request))
            .map_err(|_| update_waiting())??;
        if let Some(execution) = staged {
            if let Err(e) = self.journal.started(cutter, &execution) {
                lock(&entry.shared).abort_start(&execution.id);
                return Err(ApiError::new(
                    503,
                    "recording-failed",
                    format!("The cut could not be recorded safely; nothing was sent ({e})."),
                ));
            }
            if let Err(error) = self.persist_queue(cutter) {
                lock(&entry.shared).abort_start(&execution.id);
                let _ = self.journal.ended(
                    &execution.id,
                    &cameo_pi_core::cutter::Ended::NotRun {
                        reason: "The queue could not be recorded before sending.".into(),
                    },
                );
                return Err(error);
            }
            let committed = self
                .users
                .admit_principal(&execution.actor.principal, || {
                    lock(&entry.shared).commit_start(&execution.id)
                })
                .unwrap_or_else(|| {
                    lock(&entry.shared).abort_start(&execution.id);
                    false
                });
            if !committed {
                lock(&entry.shared).remember_start_refusal(
                    execution.key.clone(),
                    execution.fingerprint.clone(),
                    execution.id.clone(),
                );
                return self.confirmed_start_result(Err(Refusal::StartCancelled {
                    execution: execution.id,
                }));
            }
        }
        Ok(answer)
    }

    /// A definitive pre-release refusal is returned only after its receipt is synced.
    /// Replays retry a failed write rather than claiming durability or reporting Started.
    fn confirmed_start_result(
        &self,
        result: std::result::Result<Answer, Refusal>,
    ) -> Result<Answer> {
        if let Err(Refusal::StartCancelled { execution }) = &result {
            self.journal.start_refused(execution)
                .map_err(|e| ApiError::new(503, "recording-failed", format!("Nothing was sent, but the cancelled Start could not be recorded safely ({e}). Retry this request.")))?;
        }
        result.map_err(Into::into)
    }

    /// The updater must check this again immediately before a graceful restart.
    /// A queued turn is idle; an execution, pause or stop confirmation is not.
    pub fn update_ready(&self) -> bool {
        self.updates.ready(|| {
            self.cutters
                .iter()
                .all(|entry| lock(&entry.shared).view().activity == "idle")
        })
    }

    pub fn start_result(&self, cutter: &str, key: &str) -> Result<Answer> {
        // A lookup cannot acknowledge a Start before its execution record is synced.
        let _acceptance = self.revisions.lock().unwrap_or_else(|p| p.into_inner());
        let refusal = lock(&self.cutter(cutter)?.shared).start_refusal(key);
        if let Some(refusal) = refusal {
            return self.confirmed_start_result(Err(refusal));
        }
        lock(&self.cutter(cutter)?.shared)
            .start_result(key)
            .ok_or_else(|| {
                ApiError::new(
                    404,
                    "start-not-found",
                    "No accepted Start with this key is recorded.",
                )
            })
    }

    /// A person confirms the loaded mat has fresh material, though it wasn't seen loading.
    pub fn confirm_fresh(&self, cutter: &str, actor: Actor) -> Result<Answer> {
        Ok(lock(&self.cutter(cutter)?.shared).confirm_fresh(actor)?)
    }

    pub fn stop(&self, cutter: &str) -> Result<Answer> {
        let (answer, intent) = {
            let mut state = lock(&self.cutter(cutter)?.shared);
            let answer = state.stop()?;
            (answer, state.stop_intent())
        };
        if let Some(intent) = intent {
            self.journal.request_stop(&intent).map_err(|e| {
                ApiError::new(
                    503,
                    "stop-unconfirmed",
                    format!("Stop was requested but could not be recorded. Retry Stop ({e})."),
                )
            })?;
            // The job may have ended between setting its control flag and publishing the
            // intent. This check closes that race without acquiring Start's record lock.
            if self
                .journal
                .stop_already_completed(&intent.execution)
                .unwrap_or(false)
            {
                self.journal
                    .confirm_stop(&intent)
                    .map_err(|e| ApiError::new(503, "stop-unconfirmed", e.to_string()))?;
            }
        }
        Ok(answer)
    }
    pub fn pause(&self, cutter: &str) -> Result<Answer> {
        Ok(lock(&self.cutter(cutter)?.shared).pause()?)
    }
    pub fn resume(&self, cutter: &str) -> Result<Answer> {
        Ok(lock(&self.cutter(cutter)?.shared).resume()?)
    }
    pub fn release(&self, cutter: &str, turn: &str) -> Result<Answer> {
        let _revision = self.revisions.lock().unwrap_or_else(|p| p.into_inner());
        let answer = lock(&self.cutter(cutter)?.shared).release(turn)?;
        self.persist_queue(cutter)?;
        Ok(answer)
    }
    pub fn skip(&self, cutter: &str, turn: &str) -> Result<Answer> {
        let _revision = self.revisions.lock().unwrap_or_else(|p| p.into_inner());
        let answer = lock(&self.cutter(cutter)?.shared).skip(turn)?;
        self.persist_queue(cutter)?;
        Ok(answer)
    }
    pub fn remove(&self, cutter: &str, turn: &str) -> Result<Answer> {
        let _revision = self.revisions.lock().unwrap_or_else(|p| p.into_inner());
        let answer = lock(&self.cutter(cutter)?.shared).remove(turn)?;
        self.persist_queue(cutter)?;
        Ok(answer)
    }

    pub(crate) fn persist_queue(&self, cutter: &str) -> Result<()> {
        let state = lock(&self.cutter(cutter)?.shared).queue_state();
        self.queues.save(cutter, &self.boot, state)
    }

    pub(crate) fn persist_queues(&self) -> Result<()> {
        for entry in &self.cutters {
            self.persist_queue(&entry.id)?;
        }
        Ok(())
    }

    /// The practice cutter's virtual mat (spec §6).
    pub fn practice(&self, cutter: &str, load: bool) -> Result<()> {
        let sim =
            self.cutter(cutter)?.simulator.as_ref().ok_or_else(|| {
                ApiError::bad_request("Only the practice cutter has a virtual mat.")
            })?;
        // One mat at a time, as on the real Cameo: a used mat must come out before a fresh one.
        let loaded = sim.snapshot().media.is_some();
        match (load, loaded) {
            (true, true) => Err(ApiError::new(
                409,
                "mat-loaded",
                "A mat is loaded already. Unload it first.",
            )),
            (false, false) => Err(ApiError::new(409, "no-mat", "No mat is loaded.")),
            (true, false) => {
                sim.load(Media::Mat12x12);
                Ok(())
            }
            (false, true) => {
                sim.unload();
                Ok(())
            }
        }
    }

    /// Records an ended execution in its job's history (the job may have been deleted since).
    pub fn record_finished(
        &self,
        cutter_id: &str,
        cutter_name: &str,
        finished: &Finished,
        by: &str,
    ) {
        if self.persist_queue(cutter_id).is_err() {
            eprintln!("cutcraft-web: the queue checkpoint could not be written");
        }
        let ended = match &finished.ended {
            cameo_pi_core::cutter::Ended::Finished => "finished",
            cameo_pi_core::cutter::Ended::Stopped => "stopped",
            cameo_pi_core::cutter::Ended::Interrupted { .. } => "interrupted",
            cameo_pi_core::cutter::Ended::NotRun { .. } => "not-run",
        };
        let entry = HistoryEntry {
            at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
            execution: finished.execution.clone(),
            cutter: cutter_name.to_owned(),
            revision: finished.job.revision,
            kind: match finished.kind {
                Kind::Test => "test".into(),
                Kind::Main => "main".into(),
            },
            by: by.to_owned(),
            ended: ended.into(),
        };
        let _ = self.library.record(&finished.job.job_id, entry);
    }

    /// Whether a job is queued or on a cutter: it can't be moved or deleted then (spec §7.4).
    fn job_in_use(&self, job_id: &str) -> bool {
        self.cutters.iter().any(|c| {
            let view = lock(&c.shared).view();
            view.turn.is_some_and(|t| t.job.job_id == job_id)
                || view.queue.iter().any(|q| q.job.job_id == job_id)
        })
    }

    // --- The library ---------------------------------------------------------------------------

    pub fn list(&self, path: &[String]) -> Result<Listing> {
        Ok(self.library.list(path)?)
    }

    pub fn create_folder(&self, parent: &[String], name: &str) -> Result<()> {
        Ok(self.library.create_folder(parent, name)?)
    }

    pub fn delete_folder(&self, path: &[String]) -> Result<()> {
        Ok(self.library.delete_folder(path)?)
    }

    /// Renames a folder. Not while one of its jobs is queued or on a cutter, as for moving it.
    pub fn rename_folder(&self, path: &[String], name: &str) -> Result<Vec<String>> {
        if self
            .library
            .jobs_under(path)?
            .iter()
            .any(|id| self.job_in_use(id))
        {
            return Err(ApiError::new(
                409,
                "in-use",
                "A job in this folder is queued or on a cutter; the folder can't be renamed now.",
            ));
        }
        Ok(self.library.rename_folder(path, name.trim())?)
    }

    /// What's in Recently deleted (spec §7.4).
    pub fn deleted(&self) -> Result<Vec<cameo_pi_core::library::DeletedItem>> {
        Ok(self.library.deleted()?)
    }

    /// Puts a deleted job back where it was. Returns its id and folder.
    pub fn restore_deleted(&self, entry: &str) -> Result<Value> {
        let (id, folder) = self.library.restore_deleted(entry)?;
        Ok(json!({ "id": id, "folder": folder }))
    }

    pub fn purge_deleted(&self, entry: &str) -> Result<()> {
        Ok(self.library.purge_deleted(entry)?)
    }

    /// A deleted job's thumbnail, drawn like a library job's.
    pub fn deleted_thumb(&self, entry: &str) -> Result<Vec<u8>> {
        let read = |file: &str| -> Result<Vec<u8>> {
            let path = self.library.deleted_file(entry, file)?;
            std::fs::read(path).map_err(|e| ApiError::new(500, "storage", e.to_string()))
        };
        let plan: CutPlan = serde_json::from_slice(&read("plan.json")?)
            .map_err(|e| ApiError::new(500, "storage", e.to_string()))?;
        let svg = String::from_utf8_lossy(&read("preview.svg")?).into_owned();
        Ok(thumbnail(&svg, plan.bounds_mm).into_bytes())
    }

    /// Moves a folder and everything in it. Not while one of its jobs is queued or on a cutter,
    /// the same as moving the job itself. Returns the folder's new path.
    pub fn move_folder(&self, path: &[String], to: &[String]) -> Result<Vec<String>> {
        if self
            .library
            .jobs_under(path)?
            .iter()
            .any(|id| self.job_in_use(id))
        {
            return Err(ApiError::new(
                409,
                "in-use",
                "A job in this folder is queued or on a cutter; the folder can't be moved now.",
            ));
        }
        Ok(self.library.move_folder(path, to)?)
    }

    pub(crate) fn stored_plan(&self, id: &str, revision: u32) -> Result<CutPlan> {
        if crate::copies::is_copy(id) {
            return Ok(self.copies.get(id, revision)?.plan);
        }
        let path = self.library.revision_file(id, revision, "plan.json")?;
        let bytes =
            std::fs::read(path).map_err(|e| ApiError::new(500, "storage", e.to_string()))?;
        serde_json::from_slice(&bytes).map_err(|e| ApiError::new(500, "storage", e.to_string()))
    }

    /// A job's details, and one revision with its loading steps: the current revision unless
    /// another is asked for, so a cutter page describes exactly the revision its turn cuts.
    pub fn job(&self, id: &str, revision: Option<u32>) -> Result<Value> {
        if crate::copies::is_copy(id) {
            let copy = self.copies.get(id, revision.unwrap_or(1))?;
            let plan = &copy.plan;
            return Ok(json!({
                "immutable": true, "copy": copy.view,
                "details": {"id":id, "name":copy.view.name, "current_revision":1, "notes":"", "history":[], "times_cut":0},
                "folder": [], "revision": {"revision":1, "material":plan.material.name, "mat":plan.mat,
                    "size_mm":plan.design_size_mm, "estimate_s":plan.estimate_s, "digest":copy.view.digest},
                "settings": null, "material_drift": null,
                "steps": loading_steps(plan), "loaded_steps":setup_steps(plan), "mirror":plan.mirror, "blade":plan.material.blade,
            }));
        }
        let details = self.library.details(id)?;
        let number = revision.unwrap_or(details.current_revision);
        let revision = self.library.revision(id, number)?;
        let plan = self.stored_plan(id, number)?;
        // The settings Adjust starts from, and any drift from CutCraft's current material.
        let (settings, drift) = self.settings_of(id, number).unwrap_or((Value::Null, None));
        Ok(json!({
            "details": details,
            "folder": self.library.folder_of(id)?,
            "revision": revision,
            "settings": settings,
            "material_drift": drift,
            "steps": loading_steps(&plan),
            "loaded_steps": setup_steps(&plan),
            "mirror": plan.mirror,
            "blade": plan.material.blade,
        }))
    }

    /// What the live viewer draws (spec §12): the mat, the cutting area and every tool path in
    /// cut order, in mm.
    pub fn geometry(&self, id: &str, revision: u32) -> Result<Value> {
        Ok(crate::adjusting::geometry_of(
            &self.stored_plan(id, revision)?,
        ))
    }

    pub fn edit(
        &self,
        id: &str,
        based_on: u64,
        name: Option<&str>,
        notes: Option<&str>,
        by: &str,
    ) -> Result<JobDetails> {
        Ok(self.library.edit(id, based_on, name, notes, by)?)
    }

    pub fn move_job(&self, id: &str, to: &[String]) -> Result<()> {
        if self.job_in_use(id) {
            return Err(ApiError::new(
                409,
                "in-use",
                "This job is queued or on a cutter; it can't be moved now.",
            ));
        }
        Ok(self.library.move_job(id, to)?)
    }

    pub fn delete_job(&self, id: &str) -> Result<()> {
        if self.job_in_use(id) {
            return Err(ApiError::new(
                409,
                "in-use",
                "This job is queued or on a cutter; it can't be deleted now.",
            ));
        }
        Ok(self.library.delete_job(id)?)
    }

    /// Validates an upload (spec §10) and stores it as a new job or a new revision. Uploads are
    /// idempotent by key (spec §9.1): a retry gets the first result, and a retry that arrives
    /// while the first is still running waits for it rather than storing a second job.
    pub fn upload(&self, upload: Upload, by: &str) -> Result<JobDetails> {
        self.upload_from(upload, by, None)
    }

    /// An upload, or (with `adjusted_from`) a revision made on cameo-pi by Adjust.
    pub(crate) fn upload_from(
        &self,
        upload: Upload,
        by: &str,
        adjusted_from: Option<u32>,
    ) -> Result<JobDetails> {
        self.upload_with_base(upload, by, adjusted_from, None, None)
    }

    /// A design-session Save compares its base while holding the same lock as publishing.
    pub(crate) fn upload_with_base(
        &self,
        upload: Upload,
        by: &str,
        adjusted_from: Option<u32>,
        expected: Option<u32>,
        receipt: Option<Vec<u8>>,
    ) -> Result<JobDetails> {
        let fingerprint = {
            use sha2::{Digest, Sha256};
            let mut h = Sha256::new();
            h.update(upload.folder.join("/").as_bytes());
            h.update([0]);
            h.update(upload.name.as_bytes());
            h.update([0]);
            h.update(upload.job_id.as_deref().unwrap_or("").as_bytes());
            h.update([0]);
            h.update(serde_json::to_vec(&expected).expect("revision serializes"));
            h.update(&upload.project);
            h.update(&upload.plan);
            format!("{:x}", h.finalize())
        };
        let key = upload.key.clone();
        {
            let mut uploads = self.uploads.lock().unwrap_or_else(|p| p.into_inner());
            loop {
                match uploads.get(&key) {
                    None => {
                        uploads.insert(key.clone(), UploadKey::InFlight(fingerprint.clone()));
                        break;
                    }
                    Some(UploadKey::InFlight(seen) | UploadKey::Done(seen, _))
                        if *seen != fingerprint =>
                    {
                        return Err(Refusal::KeyReused.into());
                    }
                    Some(UploadKey::Done(_, details)) => return Ok(details.clone()),
                    Some(UploadKey::InFlight(_)) => {
                        uploads = self
                            .upload_done
                            .wait(uploads)
                            .unwrap_or_else(|p| p.into_inner());
                    }
                }
            }
        }
        let result = self.upload_checked(upload, by, adjusted_from, expected, receipt);
        let mut uploads = self.uploads.lock().unwrap_or_else(|p| p.into_inner());
        match &result {
            Ok(details) => {
                uploads.insert(key, UploadKey::Done(fingerprint, details.clone()));
            }
            // A failed upload may be tried again with the same key.
            Err(_) => {
                uploads.remove(&key);
            }
        }
        self.upload_done.notify_all();
        result
    }

    fn upload_checked(
        &self,
        upload: Upload,
        by: &str,
        adjusted_from: Option<u32>,
        expected: Option<u32>,
        receipt: Option<Vec<u8>>,
    ) -> Result<JobDetails> {
        // A folder of its own, so simultaneous uploads never touch each other's files.
        let stage = self.staging.join(crate::keys::random_hex(12));
        let checked = validate::validate(
            &upload.project,
            &upload.plan,
            &upload.planner,
            &CAMEO_1,
            &self.machine,
            &stage,
        )
        .map_err(|message| ApiError::new(422, "invalid-upload", message));
        let _ = std::fs::remove_dir_all(&stage);
        let checked = checked?;

        let plan_json = serde_json::to_vec_pretty(&checked.plan)
            .map_err(|e| ApiError::new(500, "storage", e.to_string()))?;
        let preview = cutcraft_path::preview_svg(&checked.plan);
        let files = RevisionFiles {
            receipt: receipt.as_deref(),
            project: &upload.project,
            plan: &plan_json,
            preview_svg: preview.as_bytes(),
        };
        let plan = &checked.plan;
        let meta = RevisionMeta {
            schema_version: REVISION_SCHEMA,
            revision: 0,
            created_at: 0,
            created_by: by.to_owned(),
            model: CAMEO_1.name.into(),
            material: plan.material.name.clone(),
            mat: serde_json::to_value(plan.mat)
                .ok()
                .and_then(|v| v.as_str().map(str::to_owned))
                .unwrap_or_default(),
            size_mm: plan.design_size_mm,
            estimate_s: plan.estimate_s,
            digest: checked.runnable.digest.clone(),
            planner: if checked.derivation_verified {
                upload.planner.clone()
            } else {
                format!("{} (derivation not independently verified)", upload.planner)
            },
            adjusted_from,
        };
        match &upload.job_id {
            None => self
                .library
                .add_job(&upload.folder, &upload.name, &files, meta, by)
                .map_err(Into::into),
            Some(id) => {
                let _revisions = self.revisions.lock().unwrap_or_else(|p| p.into_inner());
                if let Some(expected) = expected
                    && self.library.details(id)?.current_revision != expected
                {
                    return Err(ApiError::new(
                        409,
                        "saved-elsewhere",
                        "Someone saved this project since you opened it. Reload it, or Save As a new project.",
                    ));
                }
                let details = self.library.add_revision(id, &files, meta, by)?;
                for entry in &self.cutters {
                    lock(&entry.shared).job_updated(id, details.current_revision);
                    self.persist_queue(&entry.id)?;
                }
                Ok(details)
            }
        }
    }

    /// Save preparation work, including unresolved questions. This trusted entry receives a
    /// snapshot from the isolated worker, never an uploaded client's claimed cut plan. Cutting
    /// still validates and freezes its own copy; saving is not certification to run a cutter.
    pub(crate) fn save_preparation(
        &self,
        upload: Upload,
        by: &str,
        expected: Option<u32>,
        receipt: Option<Vec<u8>>,
    ) -> Result<JobDetails> {
        let project: cutcraft_job::ProjectFile = serde_json::from_slice(&upload.project)
            .map_err(|e| ApiError::new(422, "project", e.to_string()))?;
        project
            .source
            .bytes()
            .map_err(|e| ApiError::new(422, "project", e))?;
        let sheet = project
            .project
            .sheets
            .first()
            .ok_or_else(|| ApiError::bad_request("The project has no sheet."))?;
        let plan = cutcraft_path::plan_sheet(&project.project, &sheet.id)
            .map_err(|e| ApiError::new(422, "plan", e))?;
        let plan_json =
            serde_json::to_vec(&plan).map_err(|e| ApiError::new(500, "storage", e.to_string()))?;
        let preview = cutcraft_path::preview_svg(&plan);
        let files = RevisionFiles {
            receipt: receipt.as_deref(),
            project: &upload.project,
            plan: &plan_json,
            preview_svg: preview.as_bytes(),
        };
        let meta = RevisionMeta {
            schema_version: REVISION_SCHEMA,
            revision: 0,
            created_at: 0,
            created_by: by.into(),
            model: CAMEO_1.name.into(),
            material: plan.material.name.clone(),
            mat: serde_json::to_value(plan.mat)
                .ok()
                .and_then(|v| v.as_str().map(str::to_owned))
                .unwrap_or_default(),
            size_mm: plan.design_size_mm,
            estimate_s: plan.estimate_s,
            // Only a frozen, validated copy has a runnable digest.
            digest: String::new(),
            planner: validate::PLANNER.into(),
            adjusted_from: None,
        };
        let _revisions = self.revisions.lock().unwrap_or_else(|p| p.into_inner());
        match &upload.job_id {
            None => self
                .library
                .add_job(&upload.folder, &upload.name, &files, meta, by)
                .map_err(Into::into),
            Some(id) => {
                if expected != Some(self.library.details(id)?.current_revision) {
                    return Err(ApiError::new(
                        409,
                        "saved-elsewhere",
                        "Someone saved this project since you opened it. Reload it, or Save As a new project.",
                    ));
                }
                let details = self.library.add_revision(id, &files, meta, by)?;
                for entry in &self.cutters {
                    lock(&entry.shared).job_updated(id, details.current_revision);
                    self.persist_queue(&entry.id)?;
                }
                Ok(details)
            }
        }
    }

    /// A revision's file for download: the project, the original design, or the cut lines.
    pub fn download(
        &self,
        id: &str,
        revision: u32,
        what: &str,
    ) -> Result<(String, String, Vec<u8>)> {
        if crate::copies::is_copy(id) {
            // Only the current sheet's preview is shared at the cutter. Original artwork and
            // project/source bytes remain private, including sheets not chosen for cutting.
            if !matches!(what, "preview" | "thumb" | "cut-lines") {
                return Err(ApiError::not_found());
            }
            let copy = self.copies.get(id, revision)?;
            let svg = cutcraft_path::preview_svg(&copy.plan);
            let bytes = if what == "thumb" {
                thumbnail(&svg, copy.plan.bounds_mm).into_bytes()
            } else {
                svg.into_bytes()
            };
            return Ok((
                format!("{}.svg", copy.view.name),
                "image/svg+xml".into(),
                bytes,
            ));
        }
        let read = |file: &str| -> Result<Vec<u8>> {
            let path = self.library.revision_file(id, revision, file)?;
            std::fs::read(path).map_err(|e| ApiError::new(500, "storage", e.to_string()))
        };
        let name = self.library.details(id)?.name;
        match what {
            "project" => Ok((
                format!("{name}.cutcraft"),
                "application/json".into(),
                read("project.cutcraft")?,
            )),
            "preview" => Ok((
                format!("{name}.svg"),
                "image/svg+xml".into(),
                read("preview.svg")?,
            )),
            "thumb" => {
                let plan: CutPlan = serde_json::from_slice(&read("plan.json")?)
                    .map_err(|e| ApiError::new(500, "storage", e.to_string()))?;
                let svg = String::from_utf8_lossy(&read("preview.svg")?).into_owned();
                Ok((
                    format!("{name} thumbnail.svg"),
                    "image/svg+xml".into(),
                    thumbnail(&svg, plan.bounds_mm).into_bytes(),
                ))
            }
            "cut-lines" => {
                let plan: CutPlan = serde_json::from_slice(&read("plan.json")?)
                    .map_err(|e| ApiError::new(500, "storage", e.to_string()))?;
                Ok((
                    format!("{name} cut lines.svg"),
                    "image/svg+xml".into(),
                    cutcraft_path::preview_svg(&plan).into_bytes(),
                ))
            }
            "design" => {
                let path = self
                    .library
                    .revision_file(id, revision, "project.cutcraft")?;
                let project = ProjectFile::open(&path).map_err(ApiError::bad_request)?;
                let bytes = project.source.bytes().map_err(ApiError::bad_request)?;
                Ok((
                    project.source.file_name.clone(),
                    "application/octet-stream".into(),
                    bytes,
                ))
            }
            _ => Err(ApiError::not_found()),
        }
    }
}

fn inches(mm: f64) -> String {
    let inches = mm / 25.4;
    format!("{:.1} in", inches)
}

/// The loading steps for a plan, in plain words, as the web interface shows them at the cutter
/// (spec §12). Cameo-pi's own wording; the same facts CutCraft's Cut screen gives.
pub fn loading_steps(plan: &CutPlan) -> Vec<String> {
    let mut steps = setup_steps(plan);
    let load = "Line the mat up with the guide and press Load Mat on the Cameo, top edge first.";
    let at = steps.len() - usize::from(plan.mirror);
    steps.insert(at, load.into());
    steps
}

/// The steps that still apply once a mat is loaded: the material and its placement, the blade,
/// the material's notes and mirroring. Only the loading itself is left out.
pub fn setup_steps(plan: &CutPlan) -> Vec<String> {
    let material = &plan.material;
    let side = if material.mirror {
        "shiny side down"
    } else {
        "backing paper down"
    };
    let mat = match plan.mat {
        cutcraft_job::Mat::Mat12x12 => "12 × 12 in mat",
        cutcraft_job::Mat::Mat12x24 => "12 × 24 in mat",
        cutcraft_job::Mat::Roll => "roll",
    };
    let mut steps = Vec::new();
    match (plan.piece_mm, plan.bounds_mm) {
        (Some([w, h]), _) => steps.push(format!(
            "Put your {} × {} piece of {}, {side}, in the top-left corner of the {mat}.",
            inches(w),
            inches(h),
            material.name
        )),
        (None, Some([x0, y0, x1, y1])) => steps.push(format!(
            "Put {}, {side}, on the {mat}, covering at least {} × {} from the top-left corner \
             (the cut sits {} from the left, {} from the top).",
            material.name,
            inches(x1),
            inches(y1),
            inches(x0),
            inches(y0)
        )),
        (None, None) => steps.push(format!("Put {}, {side}, on the {mat}.", material.name)),
    }
    steps.push(format!("Set the blade to {}.", material.blade));
    if !material.notes.trim().is_empty() {
        steps.push(material.notes.trim().to_owned());
    }
    if plan.mirror {
        steps.push("This cut is mirrored, as iron-on needs.".into());
    }
    steps
}

/// The preview cropped to the design, for library lists: the whole mat would leave a small
/// design a speck. Only the outer `<svg>` tag is replaced; the drawing is the Pi's own.
pub fn thumbnail(svg: &str, bounds: Option<[f64; 4]>) -> String {
    let (Some([x0, y0, x1, y1]), Some(start)) = (bounds, svg.find("<svg")) else {
        return svg.to_owned();
    };
    let Some(end) = svg[start..].find('>').map(|i| start + i + 1) else {
        return svg.to_owned();
    };
    let margin = 4.0;
    format!(
        r#"{}<svg xmlns="http://www.w3.org/2000/svg" viewBox="{} {} {} {}" font-family="sans-serif">{}"#,
        &svg[..start],
        x0 - margin,
        y0 - margin,
        x1 - x0 + 2.0 * margin,
        y1 - y0 + 2.0 * margin,
        &svg[end..]
    )
}
