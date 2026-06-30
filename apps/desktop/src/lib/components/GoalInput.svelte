<script lang="ts">
  import { goalInput, contextInput } from '$lib/stores/analysis';
  import { listGoals, type GoalRecord } from '$lib/api';
  import { onMount } from 'svelte';

  let goals: GoalRecord[] = [];
  let showPresets = false;

  onMount(async () => {
    try {
      goals = await listGoals();
    } catch {
      // Tauri not available in dev
    }
  });

  function presetSelect(preset: GoalRecord) {
    $goalInput = preset.query;
    $contextInput = preset.context ?? '';
    showPresets = false;
  }
</script>

<div class="goal-input">
  <input
    type="text"
    placeholder="What are you looking for?"
    bind:value={$goalInput}
  />
  <input
    type="text"
    placeholder="Context (optional)"
    bind:value={$contextInput}
  />
  <button on:click={() => showPresets = !showPresets}>
    Presets ({goals.length})
  </button>
  {#if showPresets && goals.length}
    <div class="presets">
      {#each goals as g}
        <button on:click={() => presetSelect(g)}>
          {g.name}
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .goal-input {
    display: flex;
    gap: 0.5rem;
    margin: 1rem 0;
    flex-wrap: wrap;
  }
  input {
    flex: 1;
    min-width: 200px;
    padding: 0.5rem;
    border: 1px solid #334155;
    border-radius: 4px;
    background: #1e293b;
    color: #fff;
  }
  .presets {
    display: flex;
    flex-wrap: wrap;
    gap: 0.25rem;
    width: 100%;
    margin-top: 0.5rem;
  }
  .presets button {
    font-size: 0.8rem;
    padding: 2px 8px;
    background: #334155;
    border: none;
    color: #fff;
    border-radius: 4px;
    cursor: pointer;
  }
  .presets button:hover {
    background: #475569;
  }
</style>
