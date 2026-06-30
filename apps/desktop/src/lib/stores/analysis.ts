import { writable, derived } from 'svelte/store';
import type { AggregatedReport, AnalysisRequest } from '$lib/api';
import { analyzePaths } from '$lib/api';

export const currentReport = writable<AggregatedReport | null>(null);
export const isAnalyzing = writable(false);
export const error = writable<string | null>(null);
export const goalInput = writable('');
export const contextInput = writable('');

export async function runAnalysis(paths: string[], goal?: string, context?: string) {
  isAnalyzing.set(true);
  error.set(null);
  try {
    const request: AnalysisRequest = {
      paths,
      goal,
      context,
      depth: 'recursive',
      includeHidden: false,
    };
    const report = await analyzePaths(request);
    currentReport.set(report);
  } catch (e: any) {
    error.set(e?.message ?? String(e));
  } finally {
    isAnalyzing.set(false);
  }
}

export const hasRelevance = derived(currentReport, ($r) => !!($r?.relevance));
