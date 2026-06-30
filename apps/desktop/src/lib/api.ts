import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type {
  AnalysisRequest,
  AggregatedReport,
  SelectionEvent,
  AppConfig,
} from '@file-inspector/shared-types';

// Re-export types for convenience
export type { AnalysisRequest, AggregatedReport, SelectionEvent, AppConfig };

export interface ScanRecord {
  id: string;
  started_at: string;
  completed_at: string | null;
  root_path: string;
  total_files: number;
  total_folders: number;
  total_size: number;
  status: string;
  error_message: string | null;
}

export interface GoalRecord {
  id: string;
  name: string;
  query: string;
  context: string | null;
  created_at: string;
  usage_count: number;
}

export async function analyzePaths(request: AnalysisRequest): Promise<AggregatedReport> {
  return invoke('analyze_paths', { request });
}

export async function getRecentScans(): Promise<ScanRecord[]> {
  return invoke('get_recent_scans');
}

export async function getScanReport(id: string): Promise<AggregatedReport | null> {
  return invoke('get_scan_report', { id });
}

export async function saveGoal(name: string, query: string, context?: string): Promise<string> {
  return invoke('save_goal', { name, query, context });
}

export async function listGoals(): Promise<GoalRecord[]> {
  return invoke('list_goals');
}

export async function getConfig(): Promise<AppConfig> {
  return invoke('get_config');
}

export function onSelectionComplete(callback: (event: SelectionEvent) => void) {
  return listen<SelectionEvent>('selection-complete', (e) => callback(e.payload));
}
