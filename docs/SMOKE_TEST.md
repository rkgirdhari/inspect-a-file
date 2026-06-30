# File Inspector — Smoke Test Checklist

Manual verification checklist for each release candidate.
Complete on a clean machine (no prior installs) for each OS.

## Windows 10 / 11

### Installation
- [ ] Download installer from releases page
- [ ] Run installer — no UAC prompt issues
- [ ] Default install path correct: `C:\Program Files\FileInspector`
- [ ] Start Menu shortcut created
- [ ] Desktop shortcut created (if selected)
- [ ] App launches after install

### First Run
- [ ] App window appears within 3 seconds
- [ ] No crash on first launch
- [ ] Empty state shown (no scans yet)
- [ ] Settings accessible
- [ ] Ollama detection works (if installed)
- [ ] Hotkey registration succeeds (Ctrl+Shift+Drag)

### Core Functionality
- [ ] Hotkey + drag selects files on desktop
- [ ] Selection overlay renders correctly
- [ ] Release triggers analysis
- [ ] Progress indicator shows during analysis
- [ ] Results panel populates within 3 seconds for <100 files
- [ ] Synopsis text appears
- [ ] Completion assessment bars render
- [ ] Relevance scores appear (if goal set)
- [ ] File list is scrollable
- [ ] Clicking a file shows details

### Fallback Behavior
- [ ] Disable Ollama → heuristic mode activates
- [ ] Fallback banner appears in UI
- [ ] Results still generate (degraded but functional)

### Persistence
- [ ] Scan saves to history automatically
- [ ] History panel shows saved scan
- [ ] Can re-open saved scan from history
- [ ] Can delete scan from history
- [ ] Goal presets save and load

### Settings
- [ ] Hotkey can be changed
- [ ] AI provider can be switched
- [ ] Resource limits adjustable
- [ ] Theme toggle works
- [ ] Settings persist after restart

### Debug Mode
- [ ] Debug panel accessible from settings
- [ ] Enabling debug mode captures events
- [ ] Events appear in debug panel
- [ ] Export debug log produces JSON file

### Uninstall
- [ ] Uninstaller removes all program files
- [ ] Start Menu shortcut removed
- [ ] Desktop shortcut removed
- [ ] Option to preserve user data works
- [ ] No leftover registry entries

### Performance
- [ ] Idle memory < 150MB (check Task Manager)
- [ ] 1000-file scan completes in < 5 seconds
- [ ] No UI freezing during scan
- [ ] Minimizing releases memory

### Error Handling
- [ ] Selecting nonexistent path → graceful error, no crash
- [ ] Corrupting DB → recovery on next launch
- [ ] Killing Ollama mid-scan → fallback activates

## macOS (if supported)

- [ ] DMG mounts and installs
- [ ] App appears in Applications
- [ ] No Gatekeeper warnings (if signed)
- [ ] Hotkey works (Cmd+Shift+Drag)
- [ ] All core functionality works
- [ ] Uninstall removes app cleanly

## Linux (if supported)

- [ ] AppImage runs
- [ ] .deb installs
- [ ] Hotkey works (may require additional permissions)
- [ ] All core functionality works

## Sign-Off

- Tester: _______________
- Date: _______________
- Version: _______________
- OS: _______________
- Result: [ ] PASS  [ ] FAIL
- Notes: _________________________________________________

---

**Status:** ✅ Created (Phase 6 Supplemental)
