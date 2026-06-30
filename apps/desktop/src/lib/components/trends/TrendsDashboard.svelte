<script lang="ts">
    import { invoke } from '@tauri-apps/api/core';
    import { onMount } from 'svelte';

    export let projectPath: string = '';

    let report: any = null;
    let loading = false;
    let error: string | null = null;
    let activeChart: 'files' | 'lines' | 'maturity' | 'complexity' = 'maturity';

    const chartWidth = 560;
    const chartHeight = 180;
    const padding = { top: 20, right: 20, bottom: 40, left: 50 };

    async function loadTrends() {
        if (!projectPath) return;
        loading = true;
        error = null;
        try {
            report = await invoke('get_trend_report', { projectPath });
        } catch (e) {
            error = String(e);
        } finally {
            loading = false;
        }
    }

    onMount(() => {
        if (projectPath) loadTrends();
    });

    $: points = report?.data_points ?? [];
    $: analysis = report?.analysis;

    function getChartValues(key: string) {
        return points.map((p: any) => p.metrics[key] ?? 0);
    }

    function buildPath(values: number[], width: number, height: number): string {
        if (values.length < 2) return '';
        const minV = Math.min(...values);
        const maxV = Math.max(...values) || 1;
        const w = width - padding.left - padding.right;
        const h = height - padding.top - padding.bottom;

        const pts = values.map((v, i) => {
            const x = padding.left + (i / (values.length - 1)) * w;
            const y = padding.top + h - ((v - minV) / (maxV - minV)) * h;
            return `${x},${y}`;
        });

        return `M${pts.join(' L')}`;
    }

    function buildArea(values: number[], width: number, height: number): string {
        if (values.length < 2) return '';
        const minV = Math.min(...values);
        const maxV = Math.max(...values) || 1;
        const w = width - padding.left - padding.right;
        const h = height - padding.top - padding.bottom;
        const baseY = padding.top + h;

        const pts = values.map((v, i) => {
            const x = padding.left + (i / (values.length - 1)) * w;
            const y = padding.top + h - ((v - minV) / (maxV - minV)) * h;
            return `${x},${y}`;
        });

        const first = pts[0];
        const last = pts[pts.length - 1];
        const [fx] = first.split(',');
        const [lx] = last.split(',');

        return `M${fx},${baseY} L${pts.join(' L')} L${lx},${baseY} Z`;
    }

    $: chartValues = getChartValues(
        activeChart === 'files' ? 'total_files' :
        activeChart === 'lines' ? 'total_lines' :
        activeChart === 'maturity' ? 'maturity_score' : 'avg_complexity'
    );

    $: linePath = buildPath(chartValues, chartWidth, chartHeight);
    $: areaPath = buildArea(chartValues, chartWidth, chartHeight);

    function directionIcon(dir: string) {
        switch (dir) {
            case 'improving': return '📈';
            case 'declining': return '📉';
            case 'volatile': return '🌊';
            default: return '➡️';
        }
    }

    function directionColor(dir: string) {
        switch (dir) {
            case 'improving': return 'text-green-400';
            case 'declining': return 'text-red-400';
            case 'volatile': return 'text-yellow-400';
            default: return 'text-blue-400';
        }
    }

    function formatDelta(n: number) {
        return n >= 0 ? `+${n.toFixed(0)}` : n.toFixed(0);
    }
</script>

<div class="h-full flex flex-col bg-gray-900 text-gray-100">
    <!-- Header -->
    <div class="p-4 border-b border-gray-700 flex items-center justify-between">
        <h2 class="text-lg font-semibold">📈 Trend Analytics</h2>
        <button
            on:click={loadTrends}
            disabled={loading || !projectPath}
            class="px-4 py-1.5 bg-indigo-600 hover:bg-indigo-700 disabled:opacity-50 rounded text-sm font-medium"
        >
            {loading ? 'Loading...' : 'Refresh'}
        </button>
    </div>

    {#if error}
        <div class="p-3 bg-red-900/30 text-red-300 text-sm">{error}</div>
    {/if}

    {#if loading}
        <div class="flex-1 flex items-center justify-center text-gray-400">📊 Loading trend data...</div>
    {:else if !report || points.length === 0}
        <div class="flex-1 flex items-center justify-center p-8 text-center text-gray-500">
            <div>
                <p class="text-4xl mb-3">📊</p>
                <p class="text-lg font-medium mb-1">No Trend Data</p>
                <p class="text-sm">Run multiple scans on the same project to track trends over time.</p>
                {#if !projectPath}
                    <p class="text-sm mt-2">Select a project path in the toolbar to get started.</p>
                {/if}
            </div>
        </div>
    {:else}
        <div class="flex-1 overflow-y-auto p-6 space-y-6">
            <!-- Direction and velocity -->
            {#if analysis}
                <div class="grid grid-cols-2 gap-4">
                    <div class="bg-gray-800 rounded-lg p-4">
                        <h3 class="text-xs text-gray-400 uppercase mb-2">Direction</h3>
                        <div class="flex items-center gap-2">
                            <span class="text-2xl">{directionIcon(analysis.direction)}</span>
                            <span class="text-lg font-semibold capitalize {directionColor(analysis.direction)}">{analysis.direction}</span>
                        </div>
                    </div>
                    <div class="bg-gray-800 rounded-lg p-4">
                        <h3 class="text-xs text-gray-400 uppercase mb-2">Velocity</h3>
                        <p class="text-sm">Files/day: <span class="font-medium {analysis.velocity.files_per_day > 0 ? 'text-green-400' : 'text-red-400'}">{analysis.velocity.files_per_day.toFixed(1)}</span></p>
                        <p class="text-sm">Lines/day: <span class="font-medium">{analysis.velocity.lines_per_day.toFixed(0)}</span></p>
                        <p class="text-sm">Maturity/day: <span class="font-medium {analysis.velocity.maturity_change_per_day > 0 ? 'text-green-400' : 'text-red-400'}">{analysis.velocity.maturity_change_per_day.toFixed(2)}</span></p>
                    </div>
                </div>

                <!-- Delta cards -->
                {#if analysis.metrics_delta}
                    <div class="grid grid-cols-4 gap-3">
                        {#each [
                            ['Files', analysis.metrics_delta.files_delta],
                            ['Lines', analysis.metrics_delta.lines_delta],
                            ['Maturity', analysis.metrics_delta.maturity_delta],
                        ] as [label, value]}
                            <div class="bg-gray-800 rounded-lg p-3 text-center">
                                <p class="text-xs text-gray-400">{label}</p>
                                <p class="font-bold {value >= 0 ? 'text-green-400' : 'text-red-400'}">{formatDelta(value)}</p>
                            </div>
                        {/each}
                    </div>
                {/if}
            {/if}

            <!-- Time-series chart -->
            <div class="bg-gray-800 rounded-lg p-4">
                <div class="flex items-center justify-between mb-3">
                    <h3 class="text-sm font-semibold">Time Series</h3>
                    <div class="flex gap-1">
                        {#each [['maturity', 'Maturity'], ['files', 'Files'], ['lines', 'Lines']] as [key, label]}
                            <button
                                on:click={() => activeChart = key}
                                class="px-2 py-1 text-xs rounded {activeChart === key ? 'bg-indigo-600' : 'bg-gray-700 hover:bg-gray-600'}"
                            >
                                {label}
                            </button>
                        {/each}
                    </div>
                </div>

                {#if chartValues.length >= 2}
                    <svg width="100%" viewBox="0 0 {chartWidth} {chartHeight}">
                        <!-- Grid lines -->
                        {#each [0, 0.25, 0.5, 0.75, 1] as frac}
                            {@const y = padding.top + (1 - frac) * (chartHeight - padding.top - padding.bottom)}
                            <line x1={padding.left} y1={y} x2={chartWidth - padding.right} y2={y}
                                stroke="#374151" stroke-width="1" stroke-dasharray="4,4" />
                        {/each}
                        <!-- Area -->
                        <path d={areaPath} fill="#6366f1" opacity="0.15" />
                        <!-- Line -->
                        <path d={linePath} fill="none" stroke="#6366f1" stroke-width="2" stroke-linecap="round" />
                        <!-- Points -->
                        {#each chartValues as v, i}
                            {@const x = padding.left + (i / (chartValues.length - 1)) * (chartWidth - padding.left - padding.right)}
                            {@const minV = Math.min(...chartValues)}
                            {@const maxV = Math.max(...chartValues) || 1}
                            {@const y = padding.top + (chartHeight - padding.top - padding.bottom) - ((v - minV) / (maxV - minV)) * (chartHeight - padding.top - padding.bottom)}
                            <circle cx={x} cy={y} r="4" fill="#6366f1" />
                        {/each}
                    </svg>
                {:else}
                    <div class="h-24 flex items-center justify-center text-gray-500 text-sm">Need at least 2 data points</div>
                {/if}
            </div>

            <!-- Milestones -->
            {#if analysis?.milestones?.length > 0}
                <div class="bg-gray-800 rounded-lg p-4">
                    <h3 class="text-sm font-semibold mb-3">🏆 Milestones</h3>
                    <div class="space-y-2">
                        {#each analysis.milestones as m}
                            <div class="flex items-center gap-3 text-sm">
                                <span class="text-yellow-400">★</span>
                                <span class="text-gray-300">{m.description}</span>
                                <span class="text-gray-500 text-xs ml-auto">{new Date(m.timestamp).toLocaleDateString()}</span>
                            </div>
                        {/each}
                    </div>
                </div>
            {/if}

            <!-- Anomalies -->
            {#if analysis?.anomalies?.length > 0}
                <div class="bg-gray-800 rounded-lg p-4">
                    <h3 class="text-sm font-semibold mb-3">⚠️ Anomalies</h3>
                    <div class="space-y-2">
                        {#each analysis.anomalies as a}
                            <div class="bg-yellow-900/20 border border-yellow-800 rounded p-3 text-xs">
                                <p class="text-yellow-300">{a.description}</p>
                                <p class="text-gray-500 mt-1">{new Date(a.timestamp).toLocaleString()}</p>
                            </div>
                        {/each}
                    </div>
                </div>
            {/if}

            <!-- Predictions -->
            {#if analysis?.predictions?.length > 0}
                <div class="bg-gray-800 rounded-lg p-4">
                    <h3 class="text-sm font-semibold mb-3">🔮 30-Day Predictions</h3>
                    <div class="grid grid-cols-2 gap-3">
                        {#each analysis.predictions as pred}
                            <div class="bg-gray-900 rounded p-3 text-xs">
                                <p class="text-gray-400 capitalize mb-1">{pred.metric.replace(/_/g, ' ')}</p>
                                <div class="flex items-end gap-2">
                                    <span class="text-gray-300">{pred.current_value.toFixed(0)}</span>
                                    <span class="text-gray-500">→</span>
                                    <span class="font-bold {pred.predicted_value > pred.current_value ? 'text-green-400' : 'text-red-400'}">{pred.predicted_value.toFixed(0)}</span>
                                </div>
                                <p class="text-gray-600 mt-1">Confidence: {pred.confidence.toFixed(0)}%</p>
                            </div>
                        {/each}
                    </div>
                </div>
            {/if}
        </div>
    {/if}
</div>
