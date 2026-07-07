import { useState } from 'react';
import { Toolbar } from './components/Toolbar';
import { DualTree } from './components/DualTree';
import { DiffView } from './components/DiffView';
import { CompareFiles } from './components/CompareFiles';
import { TrackView } from './components/TrackView';
import { UpdateChecker } from './components/UpdateChecker';
import { About } from './components/About';
import { BugReport } from './components/BugReport';
import { BrandMark } from './components/BrandMark';
import { EmptyState } from './components/EmptyState';
import { Comparison } from './types';
import { CompareFolders } from '../wailsjs/go/main/App';

type Mode = 'folders' | 'files' | 'track';

interface DiffTarget {
  pathA: string;
  pathB: string;
  label: string;
}

// Join a folder root and a relative path. An empty rel means the file is absent
// on that side (added/removed); pass '' through so the backend diffs against empty.
function joinPath(root: string, rel: string): string {
  if (!rel) return '';
  return `${root.replace(/[/\\]+$/, '')}/${rel}`;
}

export default function App() {
  const [mode, setMode] = useState<Mode>('folders');
  const [folderA, setFolderA] = useState('');
  const [folderB, setFolderB] = useState('');
  const [comparison, setComparison] = useState<Comparison | null>(null);
  const [diffTarget, setDiffTarget] = useState<DiffTarget | null>(null);
  const [comparing, setComparing] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [trackRoot, setTrackRoot] = useState('');

  const handleCompare = async () => {
    setComparing(true);
    setError(null);
    setComparison(null);
    setDiffTarget(null);
    try {
      const result = await CompareFolders(folderA, folderB);
      setComparison(result as Comparison);
    } catch (e) {
      setError(String(e));
    } finally {
      setComparing(false);
    }
  };

  const openDiff = (relA: string, relB: string, label: string) => {
    setDiffTarget({
      pathA: joinPath(folderA, relA),
      pathB: joinPath(folderB, relB),
      label,
    });
  };

  // Warm nav: quiet clay labels; the active one goes full-strength with a thin
  // terracotta underline.
  const tab = (m: Mode, text: string) => (
    <button
      onClick={() => setMode(m)}
      className={`relative px-0.5 h-14 text-[13px] font-medium transition-colors ${
        mode === m ? 'text-clay-800' : 'text-clay-500 hover:text-clay-800'
      }`}
    >
      {text}
      {mode === m && <span className="absolute bottom-0 left-0 right-0 h-[2px] bg-terra" />}
    </button>
  );

  return (
    <div className="h-full flex flex-col bg-cream">
      {/* Warm masthead: a cream bar over the ivory canvas, single hairline below. */}
      <header className="px-4 h-14 bg-cream border-b border-clay-100 flex items-center justify-between flex-shrink-0">
        <div className="flex items-center gap-7">
          <div className="flex items-center gap-2.5">
            <BrandMark size={24} />
            <span className="font-semibold text-[15px] tracking-tight text-clay-800 leading-none">
              shtuka
            </span>
          </div>
          <div className="flex items-center gap-6">
            {tab('folders', 'Folders')}
            {tab('files', 'Files')}
            {tab('track', 'Track')}
          </div>
        </div>
        <div className="flex items-center gap-3">
        {mode === 'folders' && comparison && (
          <div className="flex items-center gap-2.5 text-xs">
            <span className="text-clay-400 tabular-nums">
              {comparison.summary.totalA} → {comparison.summary.totalB}
            </span>
            <span className="w-px h-3 bg-clay-200" />
            {comparison.summary.modified > 0 && (
              <span className="text-amber-600"><strong>{comparison.summary.modified}</strong> mod</span>
            )}
            {comparison.summary.added > 0 && (
              <span className="text-green-600"><strong>+{comparison.summary.added}</strong></span>
            )}
            {comparison.summary.removed > 0 && (
              <span className="text-red-500"><strong>−{comparison.summary.removed}</strong></span>
            )}
            {comparison.summary.renamed > 0 && (
              <span className="text-sky-600"><strong>~{comparison.summary.renamed}</strong></span>
            )}
          </div>
        )}
          <BugReport />
          <UpdateChecker />
          <About />
        </div>
      </header>

      {mode === 'folders' && (
        <>
          <Toolbar
            folderA={folderA}
            folderB={folderB}
            onFolderAChange={setFolderA}
            onFolderBChange={setFolderB}
            onCompare={handleCompare}
            comparing={comparing}
          />

          {error && (
            <div className="px-4 py-2 bg-red-50 text-red-700 text-sm border-b border-red-200 font-mono">
              {error}
            </div>
          )}

          <div className="flex-1 flex overflow-hidden relative">
            {comparison ? (
              <DualTree comparison={comparison} onOpenDiff={openDiff} />
            ) : (
              <EmptyState kind="folders" />
            )}

            {diffTarget && (
              <DiffView
                pathA={diffTarget.pathA}
                pathB={diffTarget.pathB}
                label={diffTarget.label}
                onClose={() => setDiffTarget(null)}
              />
            )}
          </div>
        </>
      )}

      {mode === 'files' && <CompareFiles />}

      {mode === 'track' && <TrackView root={trackRoot} onRootChange={setTrackRoot} />}
    </div>
  );
}
