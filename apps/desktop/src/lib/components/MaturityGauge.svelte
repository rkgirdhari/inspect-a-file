<script lang="ts">
    import type { ScanSummary } from '$lib/stores/scan';

    export let summary: ScanSummary;

    $: maturityColor = (() => {
        if (summary.overall_maturity >= 80) return '#10b981';
        if (summary.overall_maturity >= 60) return '#3b82f6';
        if (summary.overall_maturity >= 40) return '#f59e0b';
        return '#ef4444';
    })();

    $: circumference = 2 * Math.PI * 45;
    $: offset = circumference - (summary.overall_maturity / 100) * circumference;
</script>

<div class="bg-gray-800 rounded-lg p-6">
    <h3 class="text-sm font-semibold text-gray-400 uppercase mb-4">Project Maturity</h3>

    <div class="flex items-center gap-6">
        <!-- Circular Gauge -->
        <div class="relative w-32 h-32 flex-shrink-0">
            <svg class="w-full h-full transform -rotate-90" viewBox="0 0 100 100">
                <circle
                    cx="50" cy="50" r="45"
                    fill="none"
                    stroke="#374151"
                    stroke-width="8"
                />
                <circle
                    cx="50" cy="50" r="45"
                    fill="none"
                    stroke={maturityColor}
                    stroke-width="8"
                    stroke-linecap="round"
                    stroke-dasharray={circumference}
                    stroke-dashoffset={offset}
                    style="transition: stroke-dashoffset 0.5s ease;"
                />
            </svg>
            <div class="absolute inset-0 flex items-center justify-center">
                <div class="text-center">
                    <span class="text-3xl font-bold" style="color: {maturityColor}">{summary.overall_maturity}</span>
                    <span class="text-sm text-gray-400">/100</span>
                </div>
            </div>
        </div>

        <!-- Breakdown -->
        <div class="flex-1 space-y-3">
            <div>
                <div class="flex justify-between text-xs mb-1">
                    <span class="text-gray-400">Code Implementation</span>
                    <span class="font-medium">{summary.code_implementation}%</span>
                </div>
                <div class="h-2 bg-gray-700 rounded-full overflow-hidden">
                    <div class="h-full bg-blue-500 rounded-full transition-all" style="width: {summary.code_implementation}%"></div>
                </div>
            </div>

            <div>
                <div class="flex justify-between text-xs mb-1">
                    <span class="text-gray-400">Test Coverage</span>
                    <span class="font-medium">{summary.test_coverage}%</span>
                </div>
                <div class="h-2 bg-gray-700 rounded-full overflow-hidden">
                    <div class="h-full bg-green-500 rounded-full transition-all" style="width: {summary.test_coverage}%"></div>
                </div>
            </div>

            <div>
                <div class="flex justify-between text-xs mb-1">
                    <span class="text-gray-400">Documentation</span>
                    <span class="font-medium">{summary.documentation}%</span>
                </div>
                <div class="h-2 bg-gray-700 rounded-full overflow-hidden">
                    <div class="h-full bg-yellow-500 rounded-full transition-all" style="width: {summary.documentation}%"></div>
                </div>
            </div>

            <div>
                <div class="flex justify-between text-xs mb-1">
                    <span class="text-gray-400">Configuration</span>
                    <span class="font-medium">{summary.configuration}%</span>
                </div>
                <div class="h-2 bg-gray-700 rounded-full overflow-hidden">
                    <div class="h-full bg-purple-500 rounded-full transition-all" style="width: {summary.configuration}%"></div>
                </div>
            </div>
        </div>
    </div>

    <p class="mt-4 text-sm text-gray-300 italic">{summary.maturity_assessment}</p>
</div>
