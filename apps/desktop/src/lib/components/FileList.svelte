<script lang="ts">
    import type { FileRecord } from '$lib/stores/scan';

    export let files: FileRecord[];

    let searchQuery = '';
    let typeFilter: string = 'all';
    let sortBy: 'path' | 'size' | 'lines' | 'modified' = 'path';
    let sortDir: 'asc' | 'desc' = 'asc';

    $: filtered = files
        .filter(f => {
            if (typeFilter !== 'all' && f.file_type !== typeFilter) return false;
            if (searchQuery && !f.path.toLowerCase().includes(searchQuery.toLowerCase())) return false;
            return true;
        })
        .sort((a, b) => {
            let cmp = 0;
            switch (sortBy) {
                case 'path': cmp = a.path.localeCompare(b.path); break;
                case 'size': cmp = a.size - b.size; break;
                case 'lines': cmp = (a.line_count ?? 0) - (b.line_count ?? 0); break;
                case 'modified': cmp = new Date(a.modified_at).getTime() - new Date(b.modified_at).getTime(); break;
            }
            return sortDir === 'asc' ? cmp : -cmp;
        });

    function formatSize(bytes: number): string {
        if (bytes < 1024) return `${bytes} B`;
        if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
        return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
    }

    function toggleSort(col: typeof sortBy) {
        if (sortBy === col) {
            sortDir = sortDir === 'asc' ? 'desc' : 'asc';
        } else {
            sortBy = col;
            sortDir = 'asc';
        }
    }

    function typeIcon(type: string): string {
        switch (type) {
            case 'code': return '📄';
            case 'document': return '📝';
            case 'config': return '⚙️';
            case 'image': return '🖼️';
            case 'data': return '📊';
            case 'folder': return '📁';
            default: return '❓';
        }
    }
</script>

<div class="flex flex-col h-full">
    <!-- Filters -->
    <div class="p-3 border-b border-gray-700 flex items-center gap-2">
        <input
            type="text"
            bind:value={searchQuery}
            placeholder="Filter files..."
            class="flex-1 px-3 py-1.5 bg-gray-800 border border-gray-700 rounded text-sm focus:outline-none focus:border-blue-500"
        />
        <select
            bind:value={typeFilter}
            class="px-3 py-1.5 bg-gray-800 border border-gray-700 rounded text-sm focus:outline-none focus:border-blue-500"
        >
            <option value="all">All Types</option>
            <option value="code">Code</option>
            <option value="document">Documents</option>
            <option value="config">Config</option>
            <option value="image">Images</option>
            <option value="data">Data</option>
        </select>
    </div>

    <!-- Column Headers -->
    <div class="flex items-center px-4 py-2 border-b border-gray-800 text-xs text-gray-400 uppercase font-medium">
        <button class="flex-1 text-left hover:text-gray-200" on:click={() => toggleSort('path')}>
            Path {#if sortBy === 'path'}{sortDir === 'asc' ? '↑' : '↓'}{/if}
        </button>
        <button class="w-20 text-right hover:text-gray-200" on:click={() => toggleSort('size')}>
            Size {#if sortBy === 'size'}{sortDir === 'asc' ? '↑' : '↓'}{/if}
        </button>
        <button class="w-20 text-right hover:text-gray-200" on:click={() => toggleSort('lines')}>
            Lines {#if sortBy === 'lines'}{sortDir === 'asc' ? '↑' : '↓'}{/if}
        </button>
        <span class="w-16 text-right">TODOs</span>
        <span class="w-16 text-right">Errors</span>
    </div>

    <!-- File List -->
    <div class="flex-1 overflow-y-auto">
        {#each filtered as file (file.id)}
            <div class="flex items-center px-4 py-2 hover:bg-gray-800 border-b border-gray-850 text-sm group">
                <div class="flex-1 min-w-0 flex items-center gap-2">
                    <span class="text-base">{typeIcon(file.file_type)}</span>
                    <div class="min-w-0">
                        <p class="truncate font-medium" title={file.path}>{file.file_name}</p>
                        <p class="truncate text-xs text-gray-500" title={file.path}>{file.path}</p>
                    </div>
                    {#if file.language}
                        <span class="px-1.5 py-0.5 bg-gray-700 rounded text-xs text-gray-300">{file.language}</span>
                    {/if}
                </div>
                <span class="w-20 text-right text-gray-400 text-xs">{formatSize(file.size)}</span>
                <span class="w-20 text-right text-gray-400 text-xs">{file.line_count ?? '—'}</span>
                <span class="w-16 text-right text-xs {file.todo_count && file.todo_count > 0 ? 'text-yellow-400' : 'text-gray-600'}">
                    {file.todo_count ?? '—'}
                </span>
                <span class="w-16 text-right text-xs {file.error_count && file.error_count > 0 ? 'text-red-400' : 'text-gray-600'}">
                    {file.error_count ?? '—'}
                </span>
            </div>
        {/each}

        {#if filtered.length === 0}
            <div class="p-8 text-center text-gray-500 text-sm">
                No files match the current filter.
            </div>
        {/if}
    </div>

    <!-- Footer -->
    <div class="px-4 py-2 border-t border-gray-700 text-xs text-gray-400 flex justify-between">
        <span>{filtered.length} of {files.length} files</span>
        <span>{filtered.filter(f => f.file_type === 'code').length} code files</span>
    </div>
</div>
