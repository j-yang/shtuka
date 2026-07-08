export interface Summary {
  totalA: number;
  totalB: number;
  unchanged: number;
  modified: number;
  added: number;
  removed: number;
  renamed: number;
}

export interface Rename {
  from: string;
  to: string;
}

export interface Comparison {
  pathA: string;
  pathB: string;
  unchanged: string[];
  modified: string[];
  added: string[];
  removed: string[];
  renamed: Rename[];
  summary: Summary;
}

export type OpType = 'equal' | 'insert' | 'delete' | 'replace';

export interface InlineSeg {
  text: string;
  changed: boolean;
}

export interface DiffOp {
  type: OpType;
  a: number;
  b: number;
  old?: string;
  new?: string;
  // Inline char/word segments for 'replace' rows (modified-in-place lines).
  old_segs?: InlineSeg[];
  new_segs?: InlineSeg[];
}

export interface TextSummary {
  equal: number;
  insert: number;
  delete: number;
}

export interface TextResult {
  fileType: 'text';
  pathA: string;
  pathB: string;
  ops: DiffOp[];
  summary: TextSummary;
}

export type CellStatus = 'equal' | 'modified' | 'added' | 'removed';

export interface CellChange {
  status: CellStatus;
  old?: string;
  new?: string;
}

export interface GridColumn {
  name: string;
  status: 'equal' | 'added' | 'removed';
}

export interface GridRow {
  status: 'equal' | 'modified' | 'added' | 'removed';
  rowA: number;
  rowB: number;
  header: boolean;
  cells: CellChange[];
}

export interface SheetDiff {
  name: string;
  status: 'equal' | 'modified' | 'added' | 'removed';
  columns: GridColumn[];
  rows: GridRow[];
  addedRows: number;
  removedRows: number;
  modifiedRows: number;
  addedCols: number;
  removedCols: number;
}

export interface ExcelResult {
  fileType: 'excel';
  pathA: string;
  pathB: string;
  sheets: SheetDiff[];
  notes?: string[];
}

// A docx block is a paragraph, table, or image, rendered side-by-side.
export interface DocxRun {
  text: string;
  bold?: boolean;
  italic?: boolean;
  underline?: boolean;
}

export type DocxBlock =
  | { kind: 'paragraph'; runs: DocxRun[]; text: string; align?: string; heading?: number }
  | { kind: 'table'; rows: string[][] }
  | { kind: 'image'; dataUrl: string; hash: string; w?: number; h?: number };

export interface DocxRow {
  status: 'equal' | 'added' | 'removed' | 'modified';
  a?: DocxBlock;
  b?: DocxBlock;
  aSegs?: InlineSeg[];
  bSegs?: InlineSeg[];
}

export interface DocxResult {
  fileType: 'docx';
  pathA: string;
  pathB: string;
  rows: DocxRow[];
  added: number;
  modified: number;
  removed: number;
}

export interface DiffResult {
  fileType: string;
  pathA: string;
  pathB: string;
  text?: TextResult;
  excel?: ExcelResult;
  docx?: DocxResult;
  rtf?: RtfResult;
  pptx?: PptxResult;
  xml?: XmlResult;
  error?: string;
}

// --- PPTX (PowerPoint slide diff) -------------------------------------------

export interface SlideDiff {
  status: 'equal' | 'modified' | 'added' | 'removed';
  slideA: number;
  slideB: number;
  ops?: DiffOp[];
}

export interface PptxResult {
  fileType: 'pptx';
  pathA: string;
  pathB: string;
  slides: SlideDiff[];
  added: number;
  modified: number;
  removed: number;
}

// --- XML (define.xml, XSLT-rendered side-by-side) --------------------------

export interface XmlItemChg {
  value: string;
  kind: 'added' | 'removed' | 'modified';
}

export interface XmlChange {
  kind: 'added' | 'removed' | 'modified';
  elemType: string;
  oid: string;
  label: string;
  idPrefix?: string;
  domain?: string;
  varName?: string;
  changedAttrs?: string[];
  changedKeys?: string[];
  // Rendered variable-table columns this change touches (name|label|type|role|
  // length|terms|origin). Empty ⇒ whole row (added/removed variable).
  cols?: string[];
  // For CodeList: the specific terms that changed, and whether the caption did.
  items?: XmlItemChg[];
  captionChanged?: boolean;
  // Value-level (VLM) location hints.
  valueLevel?: boolean;
  parentOid?: string;
  whereVar?: string;
  whereVal?: string;
}

export interface XmlResult {
  fileType: 'xml';
  pathA: string;
  pathB: string;
  xmlA?: string;
  xmlB?: string;
  xslA?: string;
  xslB?: string;
  notes?: string[];
  changes?: XmlChange[];
}

// --- RTF (styled-table side-by-side) ---------------------------------------

export interface CellStyle {
  bg?: string;
  color?: string;
  align?: string;
  bold?: boolean;
  mono?: boolean;
  fs?: number;
  widthPct?: number;
  bt?: boolean;
  bb?: boolean;
  bl?: boolean;
  br?: boolean;
}

export interface RtfCell {
  text: string;
  style: CellStyle;
}

export interface RtfDiffCell {
  status: 'equal' | 'modified' | 'added' | 'removed';
  a?: RtfCell;
  b?: RtfCell;
  aSegs?: InlineSeg[];
  bSegs?: InlineSeg[];
}

export interface RtfDiffRow {
  status: 'equal' | 'modified' | 'added' | 'removed';
  region?: 'header' | 'body' | 'footer';
  cells: RtfDiffCell[];
}

export interface RtfResult {
  fileType: 'rtf';
  pathA: string;
  pathB: string;
  rows: RtfDiffRow[];
  added: number;
  modified: number;
  removed: number;
}

// --- Track / changelog -----------------------------------------------------

export interface Snapshot {
  seq: number;
  takenAt: number; // epoch seconds
  sourceName: string;
  sourcePath: string;
  sha256: string;
  file: string;
  note: string;
  summary: string;
}

export interface Track {
  id: string;
  name: string;
  createdAt: number;
  lastSourcePath: string;
  snapshots: Snapshot[];
}

export interface TrackSummary {
  id: string;
  name: string;
  createdAt: number;
  snapshotCount: number;
  lastSnapshotAt: number;
  lastSourcePath: string;
}

export interface SnapshotResult {
  created: boolean;
  track: Track;
  message: string;
}

export interface VarHistRow {
  seq: number;
  takenAt: number;
  present: boolean;
  cells: string[];
  changed: boolean[];
}

export interface VarHistory {
  sheet: string;
  varName: string;
  headers: string[];
  rows: VarHistRow[];
}

// Track context passed into a snapshot diff so its Excel rows can open history.
export interface TrackContext {
  root: string;
  id: string;
}

// --- PDF diff (B-primary, single-document highlight) ------------------------

// Highlight rect normalized to 0..1 (top-left origin) over a rendered page.
export interface HiRect {
  x: number;
  y: number;
  w: number;
  h: number;
}

export type ChangeKind = 'added' | 'modified' | 'removed';

export interface ChangedPage {
  page: number;
  count: number;
}

export interface RowPair {
  a?: number; // 0-based A page, absent if this row is a gap on the A side
  b?: number; // 0-based B page, absent if gap on the B side
}

export interface DocDiff {
  pagesA: number;
  pagesB: number;
  changedPagesA: ChangedPage[];
  changedPagesB: ChangedPage[];
  rows: RowPair[]; // paired page layout for single-scroll side-by-side
  changeRows: number[]; // row indices containing a change, for jump-to-next
  added: number;
  modified: number;
  removed: number;
}

export interface PageChange {
  kind: ChangeKind;
  rects: HiRect[];
  counterpart: string; // the other side's text (old/new), for hover
  text: string;
}

export interface PageLink {
  rect: HiRect;
  target: number; // 0-based destination page in the same doc
}
