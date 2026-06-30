import { writable, derived } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

export interface ScanRecord {
    id: string;
    started_at: string;
    completed_at: string | null;
    root_path: string;
    selection_x: number;
    selection_y: number;
    selection_w: number;
    selection_h: number;
    deep: boolean;
    total_files: number;
    total_folders: number;
    total_size: number;
    status: string;
    error_message: string | null;
}

export interface FileRecord {
    id: string;
    scan_id: string;
    path: string;
    file_name: string;
    extension: string | null;
    file_type: string;
    size: number;
    modified_at: string;
    created_at: string;
    content_hash: string | null;
    language: string | null;
    line_count: number | null;
    word_count: number | null;
    char_count: number | null;
    todo_count: number | null;
    error_count: number | null;
    has_tests: boolean | null;
    has_docs: boolean | null;
    summary: string | null;
    keywords_json: string | null;
    dependencies_json: string | null;
    relevance_score: number | null;
    relevance_reason: string | null;
    analyzed_at: string;
}

export interface ScanSummary {
    scan_id: string;
    total_items: number;
    total_files: number;
    total_folders: number;
    total_size: number;
    max_depth: number;
    files_by_type_json: string;
    languages_json: string;
    frameworks_json: string;
    top_keywords_json: string;
    synopsis: string;
    code_implementation: number;
    test_coverage: number;
    documentation: number;
    configuration: number;
    overall_maturity: number;
    maturity_assessment: string;
    duration_ms: number;
    created_at: string;
}

export interface ScanProgress {
    scan_id: string;
    phase: 'started' | 'analyzing' | 'persisting' | 'complete' | 'error';
    files_analyzed?: number;
    total_files?: number;
    error?: string;
}

// ─── Stores ──────────────────────────────────────────────────────

export const scans = writable<ScanRecord[]>([]);
export const currentScanId = writable<string | null>(null);
export const currentFiles = writable<FileRecord[]>([]);
export const currentSummary = writable<ScanSummary | null>(null);
export const scanProgress = writable<ScanProgress | null>(null);
export const isLoading = writable<boolean>(false);
export const error = writable<string | null>(null);

// Derived: currently selected scan
export const currentScan = derived(
    [scans, currentScanId],
    ([$scans, $id]) => $scans.find(s => s.id === $id) ?? null
);

// ─── Actions ─────────────────────────────────────────────────────

export async function loadScanHistory(): Promise<void> {
    isLoading.set(true);
    error.set(null);
    try {
        const history = await invoke<ScanRecord[]>('get_scan_history', { limit: 50 });
        scans.set(history);
    } catch (e) {
        error.set(String(e));
    } finally {
        isLoading.set(false);
    }
}

export async function loadScanDetails(scanId: string): Promise<void> {
    currentScanId.set(scanId);
    isLoading.set(true);
    error.set(null);
    try {
        const [files, summary] = await Promise.all([
            invoke<FileRecord[]>('get_scan_details', { scanId }),
            invoke<ScanSummary | null>('get_scan_summary', { scanId }),
        ]);
        currentFiles.set(files);
        currentSummary.set(summary);
    } catch (e) {
        error.set(String(e));
    } finally {
        isLoading.set(false);
    }
}

export async function deleteScan(scanId: string): Promise<void> {
    try {
        await invoke('delete_scan', { scanId });
        scans.update(s => s.filter(scan => scan.id !== scanId));
        if (currentScanId.get() === scanId) {
            currentScanId.set(null);
            currentFiles.set([]);
            currentSummary.set(null);
        }
    } catch (e) {
        error.set(String(e));
    }
}

export async function analyzePaths(paths: string[], deep: boolean, goal?: string): Promise<string> {
    return invoke<string>('analyze_paths', { paths, deep, goal });
}

export async function loadStatistics(): Promise<{ total_scans: number; total_files_analyzed: number }> {
    return invoke('get_statistics');
}

// ─── Event Listeners ─────────────────────────────────────────────

let unlisteners: Array<() => void> = [];

export async function initEventListeners(): Promise<void> {
    // Clean up existing listeners
    unlisteners.forEach(fn => fn());
    unlisteners = [];

    unlisteners.push(
        await listen<ScanProgress>('scan-started', (event) => {
            scanProgress.set({
                scan_id: event.payload.scan_id,
                phase: 'started',
            });
        })
    );

    unlisteners.push(
        await listen<{ scan_id: string; total_files: number; total_folders: number; total_size: number; duration_ms: number; synopsis: string }>('scan-complete', async (event) => {
            scanProgress.set({
                scan_id: event.payload.scan_id,
                phase: 'complete',
                files_analyzed: event.payload.total_files,
            });

            // Reload scan history and load the completed scan
            await loadScanHistory();
            await loadScanDetails(event.payload.scan_id);

            // Clear progress after a delay
            setTimeout(() => scanProgress.set(null), 3000);
        })
    );

    unlisteners.push(
        await listen<{ error: string }>('analysis-error', (event) => {
            error.set(event.payload.error);
            scanProgress.set(null);
        })
    );

    unlisteners.push(
        await listen('selection-complete', async (event: any) => {
            const resolvedPaths = event.payload?.resolved_paths ?? [];
            if (resolvedPaths.length > 0) {
                scanProgress.set({
                    scan_id: 'pending',
                    phase: 'started',
                });
            }
        })
    );
}

export function cleanupEventListeners(): void {
    unlisteners.forEach(fn => fn());
    unlisteners = [];
}
