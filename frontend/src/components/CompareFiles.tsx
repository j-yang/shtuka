import { useState } from 'react';
import { FilePicker } from './FilePicker';
import { DiffView } from './DiffView';
import { EmptyState } from './EmptyState';

function baseName(p: string): string {
  return p.split(/[/\\]/).pop() || p;
}

export function CompareFiles() {
  const [fileA, setFileA] = useState('');
  const [fileB, setFileB] = useState('');
  // The pair currently being diffed; null until the user clicks Compare.
  const [active, setActive] = useState<{ a: string; b: string } | null>(null);

  return (
    <div className="flex-1 flex flex-col overflow-hidden relative">
      <div className="border-b border-clay-100 bg-cream flex gap-3 items-end px-4 py-3 flex-shrink-0">
        <FilePicker label="File A — old" value={fileA} onChange={setFileA} />
        <div className="text-clay-300 pb-2 select-none">→</div>
        <FilePicker label="File B — new" value={fileB} onChange={setFileB} />
        <button
          onClick={() => setActive({ a: fileA, b: fileB })}
          disabled={!fileA || !fileB}
          className="px-6 py-2 rounded-md bg-terra text-white text-sm font-medium hover:bg-terra-hover disabled:opacity-40 disabled:cursor-not-allowed transition-colors whitespace-nowrap"
        >
          Compare
        </button>
      </div>

      {!active && <EmptyState kind="files" />}

      {active && (
        <DiffView
          pathA={active.a}
          pathB={active.b}
          label={`${baseName(active.a)} ↔ ${baseName(active.b)}`}
          onClose={() => setActive(null)}
        />
      )}
    </div>
  );
}
