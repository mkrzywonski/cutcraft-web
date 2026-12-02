// One address: every window opens the workspace, which arranges itself for the window's size
// (phone below 600 CSS px wide or 480 tall; developer decision, Zulip decisions #215).
// Clear the old per-browser layout override, which pointed phones at the station pages.
try { localStorage.removeItem('cutcraft.layout'); } catch { /* Storage unavailable. */ }
location.replace('/desktop');
