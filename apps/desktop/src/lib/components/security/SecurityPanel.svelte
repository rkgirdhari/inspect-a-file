<script lang="ts">
    import { invoke } from '@tauri-apps/api/core';
    import SecurityGauge from './SecurityGauge.svelte';
    import { onMount } from 'svelte';

    export let scanId: string | null = null;

    let report: any = null;
    let loading = false;
    let error: string | null = null;
    let activeTab: 'overview' | 'secrets' | 'vulnerabilities' | 'files' = 'overview';
    let severityFilter: string = 'all';

    async function runScan() {
        if (!scanId) { error = 'No scan selected'; return; }
        loading = true;
        error = null;
        try {
            report = await invoke('run_security_scan', {
                scanId,
                detectSecrets: true,
                detectVulns: true,
                minConfidence: 50,
            });
        } catch (e) {
            error = String(e);
        } finally {
            loading = false;
        }
    }

    $: secretFindings = report?.secret_findings ?? [];
    $: vulnFindings = report?.vulnerability_findings ?? [];
    $: fileSummaries = report?.file_summaries ?? [];

    $: filteredSecrets = severityFilter === 'all'
        ? secretFindings
        : secretFindings.filter((f: any) => f.severity === severityFilter);

    $: filteredVulns = severityFilter === 'all'
        ? vulnFindings
        : vulnFindings.filter((f: any) => f.severity === severityFilter);

    function severityClass(s: string) {
        switch (s) {
            case 'critical': return 'text-red-400 bg-red-900/30';
            case 'high': return 'text-orange-400 bg-orange-900/30';
            case 'medium': return 'text-yellow-400 bg-yellow-900/30';
            default: return 'text-blue-400 bg-blue-900/30';
        }
    }
</script>

<div class="h-full flex flex-col bg-gray-900 text-gray-100">
    <!-- Header -->
    <div class="p-4 border-b border-gray-700 flex items-center justify-between">
        <h2 class="text-lg font-semibold">🔐 Security Analysis</h2>
        <button
            on:click={runScan}
            disabled={loading || !scanId}
            class="px-4 py-2 bg-red-600 hover:bg-red-700 disabled:opacity-50 rounded text-sm font-medium transition-colors"
        >
            {loading ? 'Scanning...' : 'Run Security Scan'}
        </button>
    </div>

    {#if error}
        <div class="p-4 bg-red-900/30 text-red-300 text-sm">{error}</div>
    {/if}

    {#if loading}
        <div class="flex-1 flex items-center justify-center">
            <div class="text-gray-400">🔍 Scanning for security issues...</div>
        </div>
    {:else if !report}
        <div class="flex-1 flex items-center justify-center p-8 text-center text-gray-500">
            <div>
                <p class="text-4xl mb-3">🛡️</p>
                <p class="text-lg font-medium mb-1">No Security Report</p>
                <p class="text-sm">Select a scan and click "Run Security Scan" to check for secrets and vulnerabilities.</p>
            </div>
        </div>
    {:else}
        <!-- Tab bar with severity filter -->
        <div class="flex items-center justify-between border-b border-gray-700 px-2">
            <div class="flex">
                {#each ['overview', 'secrets', 'vulnerabilities', 'files'] as tab}
                    <button
                        on:click={() => activeTab = tab}
                        class="px-4 py-3 text-sm capitalize transition-colors {activeTab === tab ? 'text-red-400 border-b-2 border-red-400' : 'text-gray-400 hover:text-gray-200'}"
                    >
                        {tab}
                        {#if tab === 'secrets' && secretFindings.length}
                            <span class="ml-1 text-xs text-red-400">({secretFindings.length})</span>
                        {:else if tab === 'vulnerabilities' && vulnFindings.length}
                            <span class="ml-1 text-xs text-orange-400">({vulnFindings.length})</span>
                        {/if}
                    </button>
                {/each}
            </div>
            <select bind:value={severityFilter} class="text-xs bg-gray-800 border border-gray-700 rounded px-2 py-1">
                <option value="all">All Severities</option>
                <option value="critical">Critical</option>
                <option value="high">High</option>
                <option value="medium">Medium</option>
                <option value="low">Low</option>
            </select>
        </div>

        <div class="flex-1 overflow-y-auto">
            {#if activeTab === 'overview'}
                <div class="p-6 space-y-6">
                    <div class="flex items-start gap-6">
                        <SecurityGauge score={report.summary.security_score} />
                        <div class="flex-1 grid grid-cols-2 gap-3 pt-4">
                            {#each [
                                ['Critical', report.summary.critical_count, '#ef4444'],
                                ['High', report.summary.high_count, '#f97316'],
                                ['Medium', report.summary.medium_count, '#eab308'],
                                ['Low', report.summary.low_count, '#60a5fa'],
                            ] as [label, count, color]}
                                <div class="bg-gray-800 rounded-lg p-4 text-center">
                                    <p class="text-2xl font-bold" style="color: {color}">{count}</p>
                                    <p class="text-xs text-gray-400">{label}</p>
                                </div>
                            {/each}
                        </div>
                    </div>

                    {#if report.summary.top_findings.length > 0}
                        <div class="bg-gray-800 rounded-lg p-4">
                            <h3 class="text-sm font-semibold text-gray-400 uppercase mb-3">Top Findings</h3>
                            <div class="space-y-2">
                                {#each report.summary.top_findings as finding}
                                    <div class="flex items-center justify-between text-sm">
                                        <span class="flex items-center gap-2">
                                            <span class="px-2 py-0.5 text-xs rounded {severityClass(finding.severity)}">{finding.severity}</span>
                                            {finding.pattern_name}
                                        </span>
                                        <span class="text-gray-500 text-xs">{finding.count}×</span>
                                    </div>
                                {/each}
                            </div>
                        </div>
                    {/if}
                </div>

            {:else if activeTab === 'secrets'}
                <div class="p-4">
                    {#if filteredSecrets.length === 0}
                        <div class="text-center py-8 text-gray-500">
                            ✅ No secrets detected{severityFilter !== 'all' ? ` at ${severityFilter} severity` : ''}
                        </div>
                    {:else}
                        <div class="space-y-2">
                            {#each filteredSecrets as finding}
                                <div class="bg-gray-800 rounded-lg p-4 border-l-4 {finding.severity === 'critical' ? 'border-red-500' : finding.severity === 'high' ? 'border-orange-500' : finding.severity === 'medium' ? 'border-yellow-500' : 'border-blue-500'}">
                                    <div class="flex items-center justify-between mb-2">
                                        <span class="font-medium text-sm">{finding.pattern_name}</span>
                                        <span class="px-2 py-0.5 text-xs rounded {severityClass(finding.severity)}">{finding.severity}</span>
                                    </div>
                                    <p class="text-xs text-gray-400 font-mono truncate">{finding.file_path}:{finding.line_number}</p>
                                    <p class="text-xs text-gray-500 mt-1 font-mono bg-gray-900 rounded p-1">{finding.matched_text_redacted}</p>
                                    <p class="text-xs text-gray-500 mt-1">Confidence: {finding.confidence}%</p>
                                </div>
                            {/each}
                        </div>
                    {/if}
                </div>

            {:else if activeTab === 'vulnerabilities'}
                <div class="p-4">
                    {#if filteredVulns.length === 0}
                        <div class="text-center py-8 text-gray-500">
                            ✅ No vulnerabilities detected{severityFilter !== 'all' ? ` at ${severityFilter} severity` : ''}
                        </div>
                    {:else}
                        <div class="space-y-2">
                            {#each filteredVulns as finding}
                                <div class="bg-gray-800 rounded-lg p-4 border-l-4 {finding.severity === 'critical' ? 'border-red-500' : finding.severity === 'high' ? 'border-orange-500' : finding.severity === 'medium' ? 'border-yellow-500' : 'border-blue-500'}">
                                    <div class="flex items-center justify-between mb-2">
                                        <div class="flex items-center gap-2">
                                            <span class="font-medium text-sm">{finding.rule_name}</span>
                                            {#if finding.cwe_id}
                                                <span class="text-xs text-gray-500 font-mono">{finding.cwe_id}</span>
                                            {/if}
                                        </div>
                                        <span class="px-2 py-0.5 text-xs rounded {severityClass(finding.severity)}">{finding.severity}</span>
                                    </div>
                                    <p class="text-xs text-gray-400 font-mono truncate">{finding.file_path}:{finding.line_number}</p>
                                    <p class="text-xs text-gray-300 mt-1">{finding.description}</p>
                                    <p class="text-xs text-gray-500 mt-1 italic">→ {finding.recommendation}</p>
                                    {#if finding.code_snippet}
                                        <p class="text-xs font-mono bg-gray-900 rounded p-1 mt-2 truncate">{finding.code_snippet}</p>
                                    {/if}
                                </div>
                            {/each}
                        </div>
                    {/if}
                </div>

            {:else if activeTab === 'files'}
                <div class="p-4">
                    {#if fileSummaries.length === 0}
                        <div class="text-center py-8 text-gray-500">No files with findings</div>
                    {:else}
                        <table class="w-full text-sm">
                            <thead>
                                <tr class="text-left text-gray-400 text-xs uppercase border-b border-gray-700">
                                    <th class="p-2">File</th>
                                    <th class="p-2 text-right">Total</th>
                                    <th class="p-2 text-right">Critical</th>
                                    <th class="p-2 text-right">High</th>
                                    <th class="p-2 text-right">Secrets</th>
                                    <th class="p-2 text-right">Vulns</th>
                                </tr>
                            </thead>
                            <tbody>
                                {#each fileSummaries as f}
                                    <tr class="border-b border-gray-800 hover:bg-gray-800/50">
                                        <td class="p-2 font-mono text-xs truncate max-w-xs" title={f.file_path}>{f.file_path.split('/').pop()}</td>
                                        <td class="p-2 text-right text-sm font-bold">{f.finding_count}</td>
                                        <td class="p-2 text-right text-xs {f.critical_count > 0 ? 'text-red-400' : 'text-gray-600'}">{f.critical_count}</td>
                                        <td class="p-2 text-right text-xs {f.high_count > 0 ? 'text-orange-400' : 'text-gray-600'}">{f.high_count}</td>
                                        <td class="p-2 text-right text-xs">{f.secret_count}</td>
                                        <td class="p-2 text-right text-xs">{f.vulnerability_count}</td>
                                    </tr>
                                {/each}
                            </tbody>
                        </table>
                    {/if}
                </div>
            {/if}
        </div>
    {/if}
</div>
