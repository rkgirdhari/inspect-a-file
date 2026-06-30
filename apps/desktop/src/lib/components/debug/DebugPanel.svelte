<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';

  interface DebugEvent {
    stage: string;
    timestamp_ms: number;
    message: string;
    data: any;
    duration_ms: number | null;
  }

  let events: DebugEvent[] = [];
  let enabled = false;
  let selectedStage = '';
  let autoRefresh = true;
  let refreshInterval: ReturnType<typeof setInterval>;

  const stages = [
    { value: '', label: 'All Stages' },
    { value: 'capture', label: 'Capture' },
    { value: 'path_resolution', label: 'Path Resolution' },
    { value: 'file_discovery', label: 'File Discovery' },
    { value: 'cache_lookup', label: 'Cache Lookup' },
    { value: 'parsing', label: 'Parsing' },
    { value: 'aggregation', label: 'Aggregation' },
    { value: 'ai_synopsis', label: 'AI Synopsis' },
    { value: 'ai_completion', label: 'AI Completion' },
    { value: 'ai_relevance', label: 'AI Relevance' },
    { value: 'heuristic_fallback', label: 'Heuristic Fallback' },
    { value: 'db_persistence', label: 'DB Persistence' },
    { value: 'frontend_render', label: 'Frontend Render' },
    { value: 'debug_mode', label: 'Debug Mode' },
    { value: 'replay_load', label: 'Replay Load' },
    { value: 'replay_run', label: 'Replay Run' },
  ];

  async function loadStatus() {
    try {
      enabled = await invoke('is_debug_enabled');
    } catch (e) {
      console.warn('Debug commands not available in this build');
    }
  }

  async function loadEvents() {
    try {
      events = await invoke('get_debug_events', {
        stage: selectedStage || null
      });
    } catch (e) {
      console.warn('Failed to load debug events:', e);
    }
  }

  async function toggleDebug() {
    try {
      if (enabled) {
        await invoke('disable_debug_mode');
      } else {
        await invoke('enable_debug_mode');
      }
      enabled = !enabled;
      if (enabled) { await loadEvents(); }
    } catch (e) {
      console.warn('Failed to toggle debug mode:', e);
    }
  }

  async function clearEvents() {
    try {
      await invoke('clear_debug_events');
      events = [];
    } catch (e) {
      console.warn('Failed to clear events:', e);
    }
  }

  async function exportLog() {
    try {
      const json = await invoke('export_debug_log');
      const blob = new Blob([json as string], { type: 'application/json' });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `file-inspector-debug-${Date.now()}.json`;
      a.click();
      URL.revokeObjectURL(url);
    } catch (e) {
      console.warn('Failed to export log:', e);
    }
  }

  function formatTime(ms: number): string {
    return new Date(ms).toLocaleTimeString();
  }

  function stageColor(stage: string): string {
    const colors: Record<string, string> = {
      capture: '#3b82f6',
      path_resolution: '#8b5cf6',
      file_discovery: '#06b6d4',
      cache_lookup: '#10b981',
      parsing: '#f59e0b',
      aggregation: '#ec4899',
      ai_synopsis: '#ef4444',
      ai_completion: '#ef4444',
      ai_relevance: '#ef4444',
      heuristic_fallback: '#f97316',
      db_persistence: '#6366f1',
      frontend_render: '#14b8a6',
      debug_mode: '#a78bfa',
      replay_load: '#34d399',
      replay_run: '#fbbf24',
    };
    return colors[stage] || '#64748b';
  }

  onMount(() => {
    loadStatus();
    refreshInterval = setInterval(() => {
      if (enabled && autoRefresh) { loadEvents(); }
    }, 1000);
  });

  onDestroy(() => clearInterval(refreshInterval));
</script>

<div class="debug-panel">
  <header>
    <h2>🐛 Debug Inspector</h2>
    <div class="controls">
      <label class="toggle">
        <input type="checkbox" checked={enabled} on:change={toggleDebug} />
        <span>Debug Mode</span>
      </label>
      <select bind:value={selectedStage} on:change={loadEvents}>
        {#each stages as s}
          <option value={s.value}>{s.label}</option>
        {/each}
      </select>
      <label class="toggle">
        <input type="checkbox" checked={autoRefresh} />
        <span>Auto-Refresh</span>
      </label>
      <button on:click={loadEvents} disabled={!enabled}>Refresh</button>
      <button on:click={clearEvents} disabled={!enabled}>Clear</button>
      <button on:click={exportLog} disabled={!enabled || events.length === 0}>Export</button>
    </div>
  </header>

  {#if !enabled}
    <div class="empty">
      <p>Debug mode is disabled. Enable to capture analysis pipeline events.</p>
    </div>
  {:else if events.length === 0}
    <div class="empty">
      <p>No events captured yet. Run an analysis to see debug events.</p>
    </div>
  {:else}
    <div class="event-list">
      {#each events as event, i}
        <div class="event" style="border-left-color: {stageColor(event.stage)}">
          <div class="event-header">
            <span class="stage" style="background: {stageColor(event.stage)}">{event.stage}</span>
            <span class="time">{formatTime(event.timestamp_ms)}</span>
            {#if event.duration_ms !== null}
              <span class="duration">{event.duration_ms}ms</span>
            {/if}
          </div>
          <div class="message">{event.message}</div>
          {#if Object.keys(event.data).length > 0}
            <details>
              <summary>Data</summary>
              <pre>{JSON.stringify(event.data, null, 2)}</pre>
            </details>
          {/if}
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .debug-panel {
    font-family: system-ui;
    background: #0f172a;
    color: #e2e8f0;
    height: 100%;
    display: flex;
    flex-direction: column;
  }
  header {
    padding: 1rem;
    background: #1e293b;
    border-bottom: 1px solid #334155;
  }
  h2 { margin: 0 0 0.75rem; font-size: 1.1rem; }
  .controls {
    display: flex;
    gap: 0.5rem;
    align-items: center;
    flex-wrap: wrap;
  }
  .toggle {
    display: flex;
    align-items: center;
    gap: 4px;
    font-size: 0.85rem;
    cursor: pointer;
  }
  select, button {
    background: #334155;
    color: #e2e8f0;
    border: 1px solid #475569;
    padding: 4px 8px;
    border-radius: 4px;
    font-size: 0.85rem;
  }
  button:disabled { opacity: 0.5; cursor: not-allowed; }
  .empty {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    color: #64748b;
  }
  .event-list {
    flex: 1;
    overflow-y: auto;
    padding: 0.5rem;
  }
  .event {
    background: #1e293b;
    border-left: 3px solid;
    border-radius: 4px;
    padding: 0.5rem;
    margin-bottom: 0.5rem;
  }
  .event-header {
    display: flex;
    gap: 0.5rem;
    align-items: center;
    margin-bottom: 0.25rem;
  }
  .stage {
    font-size: 0.7rem;
    padding: 2px 6px;
    border-radius: 3px;
    color: white;
    font-weight: 600;
    text-transform: uppercase;
  }
  .time { font-size: 0.75rem; color: #64748b; }
  .duration { font-size: 0.75rem; color: #fbbf24; font-weight: 600; }
  .message { font-size: 0.85rem; margin-bottom: 0.25rem; }
  details { margin-top: 0.25rem; }
  summary { font-size: 0.75rem; color: #64748b; cursor: pointer; }
  pre {
    font-size: 0.75rem;
    background: #0f172a;
    padding: 0.5rem;
    border-radius: 4px;
    overflow-x: auto;
    margin: 0.25rem 0 0;
  }
</style>
