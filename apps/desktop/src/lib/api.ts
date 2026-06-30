import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

export interface AnalysisRequest {
  paths: string[];
  goal?: string;
  context?: string;
  depth?: 'shallow' | 'deep' | 'recursive';
  includeHidden?: boolean;
}

export interface AggregatedReport {
  id: string;
  total_items: number;
  folders: number;
  files: number;
  files_by_type: Record<string, number>;
  total_size: number;
  max_depth: number;
  synopsis: string;
  languages: string[];
  frameworks: string[];
  top_keywords: string[];
  completion: {
    code_implementation: number;
    test_coverage: number;
    documentation: number;
    configuration: number;
    overall_maturity: number;
    assessment: string;
  };
  relevance?: {
    score: number;
    matched_items: Array<{
      path: string;
      score: number;
      reason: string;
      suggested_action: 'inspect' | 'skip' | 'high-priority';
    }>;
    recommendation: string;
  };
  items: any[];
  analyzed_at: string;
  duration_ms: number;
}

export interface SelectionEvent {
  start_x: number;
  start_y: number;
  end_x: number;
  end_y: number;
  modifiers: { ctrl: boolean; shift: boolean; alt: boolean };
  timestamp: string;
  screen_id: string;
  deep: boolean;
}

export interface ScanRecord {
  id: string;
  created_at: string;
  paths: string[];
  goal: string | null;
  context: string | null;
  total_items: number;
  duration_ms: number;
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

export interface AppConfig {
  hotkey: {
    ctrl: boolean;
    shift: boolean;
    alt: boolean;
    mouse_button: 'left' | 'right' | 'middle';
  };
  ai: {
    provider: 'ollama' | 'openai';
    ollama_base_url: string;
    ollama_model: string;
    openai_api_key: string | null;
    openai_model: string;
    temperature: number;
  };
  database: {
    path: string;
  };
  ui: {
    overlay_color: string;
    overlay_opacity: number;
    panel_width: number;
  };
}
