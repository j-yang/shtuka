// The empty-state shown before any comparison. Warm and quiet, but not bare: a
// faint dot-grid fills the canvas, and a small "A → B" motif of two panels sits
// above a one-line headline. Restrained decoration — no giant watermark.
export function EmptyState({ kind }: { kind: 'folders' | 'files' }) {
  const noun = kind === 'folders' ? 'folders' : 'files';
  return (
    <div className="flex-1 relative flex flex-col items-center justify-center bg-cream select-none overflow-hidden">
      {/* Faint warm dot-grid wash behind everything. */}
      <div
        className="absolute inset-0 opacity-60"
        style={{
          backgroundImage: 'radial-gradient(#e4dccb 1px, transparent 1px)',
          backgroundSize: '22px 22px',
        }}
        aria-hidden
      />

      <div className="relative text-center">
        <PairMotif kind={kind} />
        <div className="eyebrow text-clay-400 mt-7 mb-2">Ready to compare</div>
        <h2 className="text-2xl font-semibold tracking-tight text-clay-800">
          Choose two <span className="text-terra">{noun}</span> to compare
        </h2>
        <p className="mt-2 text-sm text-clay-500">Pick a pair above, then press Compare.</p>
      </div>
    </div>
  );
}

// Two little document panels with a terracotta arrow between them — a small,
// literal picture of "compare A to B". Drawn as one inline SVG.
function PairMotif({ kind }: { kind: 'folders' | 'files' }) {
  // A tiny folder tab or a dog-eared page corner, depending on mode.
  return (
    <svg
      width="132"
      height="76"
      viewBox="0 0 132 76"
      className="mx-auto"
      aria-hidden
      fill="none"
    >
      {[0, 1].map(i => {
        const x = i === 0 ? 6 : 82;
        const accent = i === 1;
        const stroke = accent ? '#c15f3c' : '#c3bcab';
        const fill = accent ? '#f6ece5' : '#ffffff';
        return (
          <g key={i}>
            {kind === 'folders' ? (
              // Folder: tab + body.
              <>
                <path
                  d={`M${x} 20 h14 l4 -6 h14 a3 3 0 0 1 3 3 v3`}
                  stroke={stroke}
                  strokeWidth="2"
                  fill="none"
                  strokeLinejoin="round"
                />
                <rect x={x} y="20" width="44" height="40" rx="4" fill={fill} stroke={stroke} strokeWidth="2" />
              </>
            ) : (
              // File: a page with a folded corner.
              <>
                <path
                  d={`M${x} 12 h30 l14 14 v34 a4 4 0 0 1 -4 4 h-40 a4 4 0 0 1 -4 -4 v-44 a4 4 0 0 1 4 -4 z`}
                  fill={fill}
                  stroke={stroke}
                  strokeWidth="2"
                  strokeLinejoin="round"
                />
                <path d={`M${x + 30} 12 v14 h14`} stroke={stroke} strokeWidth="2" fill="none" strokeLinejoin="round" />
              </>
            )}
            {/* content lines */}
            <line x1={x + 10} y1="34" x2={x + 34} y2="34" stroke={stroke} strokeWidth="2" opacity="0.5" />
            <line x1={x + 10} y1="42" x2={x + 30} y2="42" stroke={stroke} strokeWidth="2" opacity="0.5" />
            <line x1={x + 10} y1="50" x2={x + 34} y2="50" stroke={stroke} strokeWidth="2" opacity="0.5" />
          </g>
        );
      })}
      {/* Arrow between the two panels. */}
      <g stroke="#c15f3c" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
        <line x1="58" y1="40" x2="74" y2="40" />
        <path d="M69 35 l5 5 l-5 5" fill="none" />
      </g>
    </svg>
  );
}
