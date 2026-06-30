import { z } from 'zod';

// Core types mirroring Rust serde types

export const ModifierStateSchema = z.object({
  ctrl: z.boolean(),
  shift: z.boolean(),
  alt: z.boolean(),
});

export type ModifierState = z.infer<typeof ModifierStateSchema>;

export const SelectionEventSchema = z.object({
  start_x: z.number(),
  start_y: z.number(),
  end_x: z.number(),
  end_y: z.number(),
  modifiers: ModifierStateSchema,
  timestamp: z.string(),
  screen_id: z.string(),
  deep: z.boolean(),
});

export type SelectionEvent = z.infer<typeof SelectionEventSchema>;

export const DepthSchema = z.enum(['shallow', 'deep', 'recursive']);

export const FileTypeSchema = z.enum([
  'code',
  'document',
  'config',
  'image',
  'data',
  'folder',
  'unknown',
]);

export const AnalysisRequestSchema = z.object({
  paths: z.array(z.string()),
  goal: z.string().optional(),
  context: z.string().optional(),
  depth: DepthSchema.default('deep'),
  includeHidden: z.boolean().default(false),
});

export type AnalysisRequest = z.infer<typeof AnalysisRequestSchema>;

export const FileAnalysisResultSchema = z.object({
  path: z.string(),
  file_type: FileTypeSchema,
  language: z.string().optional(),
  line_count: z.number().optional(),
  word_count: z.number().optional(),
  size: z.number(),
  last_modified: z.string(),
  summary: z.string().optional(),
  keywords: z.array(z.string()),
  dependencies: z.array(z.string()),
  has_tests: z.boolean().optional(),
  has_documentation: z.boolean().optional(),
  todo_count: z.number().optional(),
  error_count: z.number().optional(),
  relevance_score: z.number().optional(),
  relevance_reason: z.string().optional(),
  content_hash: z.string().optional(),
});

export type FileAnalysisResult = z.infer<typeof FileAnalysisResultSchema>;

export const CompletionAssessmentSchema = z.object({
  code_implementation: z.number(),
  test_coverage: z.number(),
  documentation: z.number(),
  configuration: z.number(),
  overall_maturity: z.number(),
  assessment: z.string(),
});

export const RelevanceMatchSchema = z.object({
  path: z.string(),
  score: z.number(),
  reason: z.string(),
  suggested_action: z.enum(['inspect', 'skip', 'high-priority']),
});

export const RelevanceReportSchema = z.object({
  score: z.number(),
  matched_items: z.array(RelevanceMatchSchema),
  recommendation: z.string(),
});

export const AggregatedReportSchema = z.object({
  id: z.string(),
  total_items: z.number(),
  folders: z.number(),
  files: z.number(),
  files_by_type: z.record(z.string(), z.number()),
  total_size: z.number(),
  max_depth: z.number(),
  synopsis: z.string(),
  languages: z.array(z.string()),
  frameworks: z.array(z.string()),
  top_keywords: z.array(z.string()),
  completion: CompletionAssessmentSchema,
  relevance: RelevanceReportSchema.optional(),
  items: z.array(FileAnalysisResultSchema),
  analyzed_at: z.string(),
  duration_ms: z.number(),
});

export type AggregatedReport = z.infer<typeof AggregatedReportSchema>;
export type CompletionAssessment = z.infer<typeof CompletionAssessmentSchema>;
export type RelevanceReport = z.infer<typeof RelevanceReportSchema>;
export type RelevanceMatch = z.infer<typeof RelevanceMatchSchema>;
export type FileType = z.infer<typeof FileTypeSchema>;
export type Depth = z.infer<typeof DepthSchema>;
