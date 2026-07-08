// The shtuka brand mark: the Cyrillic ш as three verticals + a base bar, set in
// a warm terracotta tile with a cream glyph. Flat, friendly — no gradient.
export function BrandMark({ size = 22 }: { size?: number }) {
  return (
    <svg width={size} height={size} viewBox="0 0 100 100" aria-label="shtuka" className="block">
      <rect width="100" height="100" rx="22" fill="#c15f3c" />
      <g fill="#faf9f5">
        <rect x="24" y="30" width="10" height="34" rx="2" />
        <rect x="45" y="30" width="10" height="34" rx="2" />
        <rect x="66" y="30" width="10" height="34" rx="2" />
        <rect x="24" y="60" width="52" height="10" rx="2" />
      </g>
    </svg>
  );
}
