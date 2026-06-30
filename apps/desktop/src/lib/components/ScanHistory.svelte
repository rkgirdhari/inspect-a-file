<script lang="ts">
    import { scans, currentScanId, loadScanDetails, deleteScan, isLoading } from '$lib/stores/scan';
    import { onMount } from 'svelte';
    import { format } from 'date-fns';

    let searchQuery = '';

    $: filteredScans = $scans.filter(scan =>
        scan.root_path.toLowerCase().includes(searchQuery.toLowerCase()) ||
        scan.id.includes(searchQuery)
    );

    function formatSize(bytes: number): string {
        if (bytes < 1024) return `${bytes} B`;
        if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
        if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
        return `${(bytes / (1024 * 1024 * 1024)).toFixed(1)} GB`;
    }

    function statusColor(status: string): string {
        switch (status) {
            case 'completed': return 'text-green-400';
            case 'running': return 'text-blue-400';
            case 'failed': return 'text-red-400';
            default: return 'text-gray-400';
        }
    }

    async function handleSelect(scanId: string) {
        await loadScanDetails(scanId);
    }

    async function handleDelete(scanId: string, e: Event) {
        e.stopPropagation();
        if (confirm('Delete this scan and all its data?')) {
            await deleteScan(scanId);
        }
    }
</script>

<div class="flex flex-col h-full bg-gray-900 text-gray-100">
    <!-- Header -->
    <div class="p-4 border-b border-gray-700">
        <h2 class="text-lg font-semibold mb-3">Scan History</h2>
        <input
            type="text"
            bind:value={searchQuery}
            placeholder="Search by path or ID..."
            class="w-full px-3 py-2 bg-gray-800 border border-gray-700 rounded text-sm focus:outline-none focus:border-blue-500"
        />
    </div>

    <!-- Scan List -->
    <div class="flex-1 overflow-y-auto">
        {#if $isLoading && $scans.length === 0}
            <div class="p-8 text-center text-gray-500">
                Loading scans...
            </div>
        {:else if filteredScans.length === 0}
            <div class="p-8 text-center text-gray-500">
                <p class="mb-2">No scans found.</p>
                <p class="text-sm">Press <kbd class="px-2 py-1 bg-gray-800 rounded">Ctrl+Shift</kbd> and drag to select files.</p>
            </div>
        {:else}
            <div class="divide-y divide-gray-800">
                {#each filteredScans as scan (scan.id)}
                    <button
                        class="w-full text-left p-4 hover:bg-gray-800 transition-colors {$currentScanId === scan.id ? 'bg-gray-800 border-l-4 border-blue-500' : ''}"
                        on:click={() => handleSelect(scan.id)}
                    >
                        <div class="flex items-start justify-between gap-2">
                            <div class="flex-1 min-w-0">
                                <div class="flex items-center gap-2 mb-1">
                                    <span class="text-xs font-mono {statusColor(scan.status)} uppercase">{scan.status}</span>
                                    {#if scan.deep}
                                        <span class="text-xs px-1.5 py-0.5 bg-purple-900 text-purple-200 rounded">DEEP</span>
                                    {/if}
                                </div>
                                <p class="text-sm font-medium truncate" title={scan.root_path}>
                                    {scan.root_path}
                                </p>
                                <div class="flex items-center gap-3 mt-1 text-xs text-gray-400">
                                    <span>{scan.total_files} files</span>
                                    <span>{formatSize(scan.total_size)}</span>
                                    <span>{format(new Date(scan.started_at), 'MMM d, HH:mm')}</span>
                                </div>
                            </div>
                            <button
                                class="text-gray-500 hover:text-red-400 transition-colors p-1"
                                on:click={(e) => handleDelete(scan.id, e)}
                                title="Delete scan"
                            >
                                <svg class="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" />
                                </svg>
                            </button>
                        </div>
                    </button>
                {/each}
            </div>
        {/if}
    </div>
</div>
