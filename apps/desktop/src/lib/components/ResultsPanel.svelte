<script lang="ts">
    import { currentFiles, currentSummary, currentScan, isLoading, isLoading as isScanning } from '$lib/stores/scan';
    import FileList from './FileList.svelte';
    import SummaryCard from './SummaryCard.svelte';
    import MaturityGauge from './MaturityGauge.svelte';

    let activeTab: 'files' | 'summary' | 'languages' = 'files';

    $: hasData = $currentFiles.length > 0;
    $: filesByType = parseJson($currentSummary?.files_by_type_json);
    $: languages = parseJson($currentSummary?.languages_json);
    $: frameworks = parseJson($currentSummary?.frameworks_json);
    $: topKeywords = parseJson($currentSummary?.top_keywords_json);

    function parseJson<T>(json: string | null | undefined): T | null {
        if (!json) return null;
        try {
            return JSON.parse(json);
        } catch {
            return null;
        }
    }

    function formatSize(bytes: number): string {
        if (bytes < 1024) return `${bytes} B`;
        if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
        if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
        return `${(bytes / (1024 * 1024 * 1024)).toFixed(1)} GB`;
    }

    function typeColor(type: string): string {
        const colors: Record<string, string> = {
            code: '#3b82f6',
            document: '#10b981',
            config: '#f59e0b',
            image: '#ec4899',
            data: '#8b5cf6',
            folder: '#6b7280',
            unknown: '#4b5563',
        };
        return colors[type] ?? '#6b7280';
    }
</script>

<div class="flex flex-col h-full bg-gray-900 text-gray-100">
    {#if $isLoading}
        <div class="flex-1 flex items-center justify-center">
            <div class="text-center">
                <div class="inline-block animate-spin rounded-full h-8 w-8 border-b-2 border-blue-500 mb-3"></div>
                <p class="text-gray-400">Loading analysis...</p>
            </div>
        </div>
    {:else if !hasData}
        <div class="flex-1 flex items-center justify-center p-8">
            <div class="text-center text-gray-500">
                <svg class="w-16 h-16 mx-auto mb-4 opacity-50" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="1.5" d="M9 17v-2m3 2v-4m3 4v-6m2 10H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
                </svg>
                <p class="text-lg font-medium mb-1">No scan selected</p>
                <p class="text-sm">Select a scan from the history or make a new selection.</p>
            </div>
        </div>
    {:else}
        <!-- Tab Bar -->
        <div class="flex border-b border-gray-700 bg-gray-850">
            <button
                class="px-4 py-3 text-sm font-medium transition-colors {activeTab === 'files' ? 'text-blue-400 border-b-2 border-blue-400' : 'text-gray-400 hover:text-gray-200'}"
                on:click={() => activeTab = 'files'}
            >
                Files ({$currentFiles.length})
            </button>
            <button
                class="px-4 py-3 text-sm font-medium transition-colors {activeTab === 'summary' ? 'text-blue-400 border-b-2 border-blue-400' : 'text-gray-400 hover:text-gray-200'}"
                on:click={() => activeTab = 'summary'}
            >
                Summary
            </button>
            <button
                class="px-4 py-3 text-sm font-medium transition-colors {activeTab === 'languages' ? 'text-blue-400 border-b-2 border-blue-400' : 'text-gray-400 hover:text-gray-200'}"
                on:click={() => activeTab = 'languages'}
            >
                Languages
            </button>
        </div>

        <!-- Tab Content -->
        <div class="flex-1 overflow-y-auto">
            {#if activeTab === 'files'}
                <FileList files={$currentFiles} />
            {:else if activeTab === 'summary'}
                <div class="p-6 space-y-6">
                    <!-- Synopsis -->
                    {#if $currentSummary}
                        <div class="bg-gray-800 rounded-lg p-4">
                            <h3 class="text-sm font-semibold text-gray-400 uppercase mb-2">Synopsis</h3>
                            <p class="text-sm leading-relaxed">{$currentSummary.synopsis}</p>
                        </div>
                    {/if}

                    <!-- Maturity Gauge -->
                    {#if $currentSummary}
                        <MaturityGauge summary={$currentSummary} />
                    {/if}

                    <!-- Stats Grid -->
                    {#if $currentSummary}
                        <div class="grid grid-cols-2 md:grid-cols-4 gap-4">
                            <div class="bg-gray-800 rounded-lg p-4">
                                <p class="text-xs text-gray-400 uppercase mb-1">Total Files</p>
                                <p class="text-2xl font-bold">{$currentSummary.total_files}</p>
                            </div>
                            <div class="bg-gray-800 rounded-lg p-4">
                                <p class="text-xs text-gray-400 uppercase mb-1">Total Size</p>
                                <p class="text-2xl font-bold">{formatSize($currentSummary.total_size)}</p>
                            </div>
                            <div class="bg-gray-800 rounded-lg p-4">
                                <p class="text-xs text-gray-400 uppercase mb-1">Max Depth</p>
                                <p class="text-2xl font-bold">{$currentSummary.max_depth}</p>
                            </div>
                            <div class="bg-gray-800 rounded-lg p-4">
                                <p class="text-xs text-gray-400 uppercase mb-1">Duration</p>
                                <p class="text-2xl font-bold">{($currentSummary.duration_ms / 1000).toFixed(2)}s</p>
                            </div>
                        </div>
                    {/if}

                    <!-- Files by Type -->
                    {#if filesByType}
                        <div class="bg-gray-800 rounded-lg p-4">
                            <h3 class="text-sm font-semibold text-gray-400 uppercase mb-3">Files by Type</h3>
                            <div class="space-y-2">
                                {#each Object.entries(filesByType) as [type, count]}
                                    <div class="flex items-center gap-3">
                                        <span class="text-sm w-20 capitalize">{type}</span>
                                        <div class="flex-1 bg-gray-700 rounded-full h-4 overflow-hidden">
                                            <div
                                                class="h-full rounded-full transition-all"
                                                style="width: {(count / ($currentSummary.total_files || 1) * 100).toFixed(1)}%; background-color: {typeColor(type)};"
                                            ></div>
                                        </div>
                                        <span class="text-sm text-gray-400 w-12 text-right">{count}</span>
                                    </div>
                                {/each}
                            </div>
                        </div>
                    {/if}

                    <!-- Top Keywords -->
                    {#if topKeywords && topKeywords.length > 0}
                        <div class="bg-gray-800 rounded-lg p-4">
                            <h3 class="text-sm font-semibold text-gray-400 uppercase mb-3">Top Keywords</h3>
                            <div class="flex flex-wrap gap-2">
                                {#each topKeywords as keyword}
                                    <span class="px-3 py-1 bg-gray-700 rounded-full text-xs">{keyword}</span>
                                {/each}
                            </div>
                        </div>
                    {/if}
                </div>
            {:else if activeTab === 'languages'}
                <div class="p-6 space-y-6">
                    <!-- Languages -->
                    {#if languages && languages.length > 0}
                        <div class="bg-gray-800 rounded-lg p-4">
                            <h3 class="text-sm font-semibold text-gray-400 uppercase mb-3">Languages Detected</h3>
                            <div class="flex flex-wrap gap-2">
                                {#each languages as lang}
                                    <span class="px-3 py-1.5 bg-blue-900 text-blue-200 rounded text-sm font-medium">{lang}</span>
                                {/each}
                            </div>
                        </div>
                    {/if}

                    <!-- Frameworks -->
                    {#if frameworks && frameworks.length > 0}
                        <div class="bg-gray-800 rounded-lg p-4">
                            <h3 class="text-sm font-semibold text-gray-400 uppercase mb-3">Frameworks & Libraries</h3>
                            <div class="flex flex-wrap gap-2">
                                {#each frameworks as fw}
                                    <span class="px-3 py-1.5 bg-purple-900 text-purple-200 rounded text-sm font-medium">{fw}</span>
                                {/each}
                            </div>
                        </div>
                    {/if}
                </div>
            {/if}
        </div>
    {/if}
</div>

<style>
    .bg-gray-850 {
        background-color: #1f2937;
    }
</style>
