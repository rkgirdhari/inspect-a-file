<script lang="ts">
    import { invoke } from '@tauri-apps/api/core';
    import { onMount } from 'svelte';

    export let scanId: string | null = null;

    let report: any = null;
    let loading = false;
    let error: string | null = null;
    let rules: any[] = [];
    let rulesYaml = '';
    let editorMode = false;
    let validationResult: any = null;
    let severityFilter = 'all';

    onMount(async () => {
        try {
            const result = await invoke<any>('list_rule_definitions');
            rules = result.rules ?? [];
        } catch (e) {
            console.error('Failed to load rules:', e);
        }
    });

    async function runCheck() {
        if (!scanId) { error = 'No scan selected'; return; }
        loading = true;
        error = null;
        try {
            report = await invoke('run_rules_check', {
                scanId,
                rulesYaml: rulesYaml || null,
            });
        } catch (e) {
            error = String(e);
        } finally {
            loading = false;
        }
    }

    async function validateYaml() {
        try {
            validationResult = await invoke('validate_rule_yaml', { yaml: rulesYaml });
        } catch (e) {
            validationResult = { valid: false, errors: [String(e)] };
        }
    }

    $: violations = report?.violations ?? [];
    $: filteredViolations = severityFilter === 'all'
        ? violations
        : violations.filter((v: any) => v.severity === severityFilter);

    function severityClass(s: string) {
        switch (s) {
            case 'error': return 'text-red-400 bg-red-900/30';
            case 'warning': return 'text-yellow-400 bg-yellow-900/30';
            case 'info': return 'text-blue-400 bg-blue-900/30';
            default: return 'text-gray-400 bg-gray-800';
        }
    }

    const defaultYaml = `# Custom Rules Example
rules:
  - id: no-console-log
    name: No Console Log
    description: console.log should not be in production code
    languages: [javascript, typescript]
    severity: warning
    enabled: true
    condition:
      type: pattern
      pattern: "console\\.log\\\\("
    message: "console.log found"
    recommendation: "Use a proper logging library"`;
</script>

<div class="h-full flex flex-col bg-gray-900 text-gray-100">
    <!-- Header -->
    <div class="p-4 border-b border-gray-700 flex items-center justify-between">
        <h2 class="text-lg font-semibold">📋 Rules Engine</h2>
        <div class="flex gap-2">
            <button
                on:click={() => { editorMode = !editorMode; if (!rulesYaml) rulesYaml = defaultYaml; }}
                class="px-3 py-1.5 bg-gray-700 hover:bg-gray-600 rounded text-sm"
            >
                {editorMode ? '← Back to Results' : '⚙ Custom Rules'}
            </button>
            <button
                on:click={runCheck}
                disabled={loading || !scanId}
                class="px-4 py-1.5 bg-yellow-600 hover:bg-yellow-700 disabled:opacity-50 rounded text-sm font-medium"
            >
                {loading ? 'Checking...' : 'Run Rules Check'}
            </button>
        </div>
    </div>

    {#if error}
        <div class="p-3 bg-red-900/30 text-red-300 text-sm">{error}</div>
    {/if}

    {#if editorMode}
        <!-- YAML Editor -->
        <div class="flex-1 flex flex-col p-4 gap-3">
            <div class="flex items-center justify-between">
                <h3 class="text-sm font-semibold">Custom Rules YAML</h3>
                <button on:click={validateYaml} class="px-3 py-1 bg-gray-700 hover:bg-gray-600 rounded text-xs">
                    Validate
                </button>
            </div>
            <textarea
                bind:value={rulesYaml}
                class="flex-1 font-mono text-xs bg-gray-800 border border-gray-700 rounded p-3 resize-none focus:outline-none focus:border-yellow-500"
                placeholder={defaultYaml}
                spellcheck="false"
            ></textarea>
            {#if validationResult}
                <div class="p-3 rounded text-xs {validationResult.valid ? 'bg-green-900/30 text-green-300' : 'bg-red-900/30 text-red-300'}">
                    {#if validationResult.valid}
                        ✅ Valid — {validationResult.rule_count} rule{validationResult.rule_count !== 1 ? 's' : ''} loaded
                    {:else}
                        ❌ Invalid: {validationResult.errors?.join(', ')}
                    {/if}
                </div>
            {/if}
        </div>
    {:else if loading}
        <div class="flex-1 flex items-center justify-center text-gray-400">⚙️ Evaluating rules...</div>
    {:else if !report}
        <!-- Rules List -->
        <div class="flex-1 overflow-y-auto p-4">
            <div class="mb-3">
                <h3 class="text-sm font-semibold text-gray-400 uppercase mb-2">Active Rules ({rules.length})</h3>
                <p class="text-xs text-gray-500">Click "Run Rules Check" to evaluate these rules against the selected scan.</p>
            </div>
            <div class="space-y-2">
                {#each rules as rule}
                    <div class="bg-gray-800 rounded-lg p-3 flex items-start justify-between">
                        <div class="flex-1 min-w-0">
                            <div class="flex items-center gap-2 mb-1">
                                <span class="font-medium text-sm">{rule.name}</span>
                                <span class="px-1.5 py-0.5 text-xs rounded {severityClass(rule.severity)}">{rule.severity}</span>
                            </div>
                            <p class="text-xs text-gray-400">{rule.description}</p>
                            <div class="flex gap-1 mt-1">
                                {#each (rule.tags ?? []) as tag}
                                    <span class="text-xs px-1.5 py-0.5 bg-gray-700 rounded text-gray-400">{tag}</span>
                                {/each}
                            </div>
                        </div>
                        <div class="w-2 h-2 rounded-full ml-3 mt-1 {rule.enabled ? 'bg-green-500' : 'bg-gray-600'}"></div>
                    </div>
                {/each}
            </div>
        </div>
    {:else}
        <!-- Rule Report -->
        <div class="flex items-center justify-between px-4 py-2 border-b border-gray-700">
            <div class="flex gap-4 text-sm">
                <span class="text-green-400 font-medium">✅ {report.summary.rules_passed} passed</span>
                <span class="text-red-400 font-medium">❌ {report.summary.rules_failed} failed</span>
                <span class="text-gray-400">Score: {report.summary.compliance_score}/100</span>
            </div>
            <select bind:value={severityFilter} class="text-xs bg-gray-800 border border-gray-700 rounded px-2 py-1">
                <option value="all">All ({violations.length})</option>
                <option value="error">Errors ({report.summary.error_count})</option>
                <option value="warning">Warnings ({report.summary.warning_count})</option>
                <option value="info">Info ({report.summary.info_count})</option>
                <option value="style">Style ({report.summary.style_count})</option>
            </select>
        </div>

        <div class="flex-1 overflow-y-auto">
            {#if filteredViolations.length === 0}
                <div class="p-8 text-center text-gray-500">
                    ✅ No violations{severityFilter !== 'all' ? ` at ${severityFilter} severity` : ''}!
                </div>
            {:else}
                <table class="w-full text-sm">
                    <thead class="sticky top-0 bg-gray-900">
                        <tr class="text-left text-gray-400 text-xs uppercase border-b border-gray-700">
                            <th class="p-3">Severity</th>
                            <th class="p-3">Rule</th>
                            <th class="p-3">File</th>
                            <th class="p-3 text-right">Line</th>
                            <th class="p-3">Message</th>
                        </tr>
                    </thead>
                    <tbody>
                        {#each filteredViolations as v}
                            <tr class="border-b border-gray-800 hover:bg-gray-800/50">
                                <td class="p-3">
                                    <span class="px-2 py-0.5 text-xs rounded {severityClass(v.severity)}">{v.severity}</span>
                                </td>
                                <td class="p-3 text-xs font-medium">{v.rule_name}</td>
                                <td class="p-3 font-mono text-xs text-gray-400 truncate max-w-xs" title={v.file_path}>
                                    {v.file_path?.split('/').pop() ?? v.file_path}
                                </td>
                                <td class="p-3 text-right text-xs text-gray-500">{v.line_number ?? '—'}</td>
                                <td class="p-3 text-xs text-gray-300">{v.message}</td>
                            </tr>
                        {/each}
                    </tbody>
                </table>
            {/if}
        </div>
    {/if}
</div>
