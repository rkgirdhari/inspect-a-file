<script lang="ts">
    import { onMount, onDestroy } from 'svelte';
    import ScanHistory from '$lib/components/ScanHistory.svelte';
    import ResultsPanel from '$lib/components/ResultsPanel.svelte';
    import { initEventListeners, cleanupEventListeners, loadScanHistory, scanProgress, analyzePaths } from '$lib/stores/scan';

    let sidebarWidth = 320;
    let isResizing = false;
    let manualPaths = '';

    onMount(async () => {
        await initEventListeners();
        await loadScanHistory();
    });

    onDestroy(() => {
        cleanupEventListeners();
    });

    function startResize() {
        isResizing = true;
        document.body.style.cursor = 'col-resize';
        document.body.style.userSelect = 'none';
    }

    function stopResize() {
        isResizing = false;
        document.body.style.cursor = '';
        document.body.style.userSelect = '';
    }

    function handleResize(e: MouseEvent) {
        if (!isResizing) return;
        sidebarWidth = Math.max(240, Math.min(480, e.clientX));
    }

    async function handleManualAnalyze() {
        const paths = manualPaths
            .split('\n')
            .map(p => p.trim())
            .filter(Boolean);

        if (paths.length === 0) {
            alert('Please enter at least one file or folder path');
            return;
        }

        manualPaths = '';
        await analyzePaths(paths, false);
    }
</script>

<svelte:window on:mousemove={handleResize} on:mouseup={stopResize} />

<div class="flex h-screen w-screen overflow-hidden bg-gray-950">
    <!-- Sidebar: Scan History -->
    <div style="width: {sidebarWidth}px" class="flex-shrink-0">
        <ScanHistory />
    </div>

    <!-- Resize Handle -->
    <div
        class="w-1 bg-gray-700 hover:bg-blue-500 cursor-col-resize transition-colors flex-shrink-0"
        on:mousedown={startResize}
        role="separator"
    ></div>

    <!-- Main Content: Results -->
    <div class="flex-1 flex flex-col min-w-0">
        <!-- Progress Bar -->
        {#if $scanProgress}
            <div class="px-4 py-2 bg-blue-900/50 border-b border-blue-800 flex items-center gap-3">
                <div class="inline-block animate-spin rounded-full h-4 w-4 border-b-2 border-blue-400"></div>
                <span class="text-sm text-blue-200">
                    {#if $scanProgress.phase === 'started'}
                        Starting analysis...
                    {:else if $scanProgress.phase === 'persisting'}
                        Persisting files...
                    {:else if $scanProgress.phase === 'complete'}
                        Analysis complete!
                    {/if}
                </span>
            </div>
        {/if}

        <!-- Quick Input Panel -->
        <div class="p-4 bg-gray-900 border-b border-gray-800">
            <div class="flex items-center gap-3">
                <input
                    type="text"
                    bind:value={manualPaths}
                    placeholder="Paste file/folder paths (one per line)..."
                    class="flex-1 px-3 py-2 bg-gray-800 border border-gray-700 rounded text-sm focus:outline-none focus:border-blue-500"
                    on:keydown={(e: KeyboardEvent) => e.key === 'Enter' && handleManualAnalyze()}
                />
                <button
                    on:click={handleManualAnalyze}
                    class="px-4 py-2 bg-blue-600 hover:bg-blue-700 text-white rounded text-sm transition-colors"
                >
                    Analyze
                </button>
            </div>
            <p class="text-xs text-gray-500 mt-2">
                Tip: Press <kbd class="px-1.5 py-0.5 bg-gray-700 rounded text-xs">Ctrl+Shift</kbd> and drag over files in Explorer to select
            </p>
        </div>

        <ResultsPanel />
    </div>
</div>
