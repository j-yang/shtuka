import { useMemo, useRef } from 'react';
import { DocxResult, DocxRow, DocxBlock, InlineSeg } from '../types';
import { useZoom, fontScale, ZoomControls } from './Zoom';

interface DocxDiffViewProps {
  result: DocxResult;
}

// Word documents render side-by-side: each aligned block (paragraph / table /
// image) sits in the same row on both sides. Added/removed blocks tint the whole
// cell; a modified paragraph highlights only the changed words. The two columns
// scroll in lockstep.
const ADDED_BG = 'rgba(34,197,94,0.12)';
const REMOVED_BG = 'rgba(239,68,68,0.12)';
const SEG_A = 'bg-red-200 text-red-900';
const SEG_B = 'bg-green-200 text-green-900';

export function DocxDiffView({ result }: DocxDiffViewProps) {
  const zoom = useZoom();
  const leftRef = useRef<HTMLDivElement>(null);
  const rightRef = useRef<HTMLDivElement>(null);
  const syncing = useRef(false);

  const onScroll = (from: 'l' | 'r') => (e: React.UIEvent<HTMLDivElement>) => {
    if (syncing.current) {
      syncing.current = false;
      return;
    }
    const target = from === 'l' ? rightRef.current : leftRef.current;
    if (target) {
      syncing.current = true;
      target.scrollTop = e.currentTarget.scrollTop;
    }
  };

  const changed = result.added + result.modified + result.removed;

  return (
    <div className="flex-1 flex flex-col min-w-0">
      <div className="px-3 py-1 border-b border-gray-100 bg-gray-50 flex items-center gap-3 text-xs flex-shrink-0">
        <span className="text-green-700">{result.added} added</span>
        <span className="text-amber-700">{result.modified} modified</span>
        <span className="text-red-700">{result.removed} removed</span>
        {changed === 0 && <span className="text-gray-400 italic">no changes detected</span>}
        <span className="ml-auto text-[10px] text-gray-400 mr-2">left: old · right: new</span>
        <ZoomControls {...zoom} />
      </div>

      <div className="flex-1 flex overflow-hidden divide-x-2 divide-gray-300" style={{ fontSize: fontScale(zoom.zoom) }}>
        <Column side="a" rows={result.rows} scrollRef={leftRef} onScroll={onScroll('l')} />
        <Column side="b" rows={result.rows} scrollRef={rightRef} onScroll={onScroll('r')} />
      </div>
    </div>
  );
}

function Column({
  side,
  rows,
  scrollRef,
  onScroll,
}: {
  side: 'a' | 'b';
  rows: DocxRow[];
  scrollRef: React.RefObject<HTMLDivElement>;
  onScroll: (e: React.UIEvent<HTMLDivElement>) => void;
}) {
  return (
    <div ref={scrollRef} onScroll={onScroll} className="flex-1 overflow-auto px-5 py-4">
      <div className="max-w-3xl mx-auto space-y-2">
        {rows.map((row, i) => (
          <RowCell key={i} row={row} side={side} />
        ))}
      </div>
    </div>
  );
}

function RowCell({ row, side }: { row: DocxRow; side: 'a' | 'b' }) {
  const block = side === 'a' ? row.a : row.b;
  // Keep both columns vertically aligned: render an empty spacer opposite an
  // added/removed block so the same row lines up on both sides.
  if (!block) {
    return <div className="min-h-[1.2em] rounded" style={{ background: side === 'a' ? REMOVED_BG : ADDED_BG, opacity: 0.4 }} />;
  }
  const bg =
    row.status === 'added'
      ? ADDED_BG
      : row.status === 'removed'
      ? REMOVED_BG
      : undefined;
  const segs = row.status === 'modified' ? (side === 'a' ? row.aSegs : row.bSegs) : undefined;
  return (
    <div className="rounded px-1" style={bg ? { background: bg } : undefined}>
      <BlockView block={block} segs={segs} side={side} />
    </div>
  );
}

function BlockView({
  block,
  segs,
  side,
}: {
  block: DocxBlock;
  segs?: InlineSeg[];
  side: 'a' | 'b';
}) {
  if (block.kind === 'image') {
    return (
      <img
        src={block.dataUrl}
        alt="embedded"
        className="max-w-full h-auto my-1 border border-gray-200 rounded"
        style={block.w ? { width: Math.min(block.w, 640) } : undefined}
      />
    );
  }
  if (block.kind === 'table') {
    return (
      <table className="border-collapse my-1 text-[0.95em]">
        <tbody>
          {block.rows.map((r, ri) => (
            <tr key={ri}>
              {r.map((c, ci) => (
                <td key={ci} className="border border-gray-300 px-2 py-0.5 align-top">
                  {c}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    );
  }
  // Paragraph. If we have word-level segments (modified), render those with
  // highlights; otherwise render the styled runs.
  const align = block.align === 'center' ? 'center' : block.align === 'right' ? 'right' : 'left';
  const headingCls =
    block.heading === 1
      ? 'text-[1.5em] font-bold'
      : block.heading === 2
      ? 'text-[1.3em] font-bold'
      : block.heading && block.heading >= 3
      ? 'text-[1.1em] font-semibold'
      : '';
  return (
    <p className={`leading-snug ${headingCls}`} style={{ textAlign: align }}>
      {segs && segs.length > 0
        ? segs.map((s, i) =>
            s.changed ? (
              <span key={i} className={`rounded-sm ${side === 'a' ? SEG_A : SEG_B}`}>
                {s.text}
              </span>
            ) : (
              <span key={i}>{s.text}</span>
            )
          )
        : block.runs.map((r, i) => (
            <span
              key={i}
              style={{
                fontWeight: r.bold ? 700 : undefined,
                fontStyle: r.italic ? 'italic' : undefined,
                textDecoration: r.underline ? 'underline' : undefined,
              }}
            >
              {r.text}
            </span>
          ))}
    </p>
  );
}
