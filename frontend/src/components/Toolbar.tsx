import { FolderPicker } from './FolderPicker';

interface ToolbarProps {
  folderA: string;
  folderB: string;
  onFolderAChange: (path: string) => void;
  onFolderBChange: (path: string) => void;
  onCompare: () => void;
  comparing: boolean;
}

export function Toolbar({
  folderA,
  folderB,
  onFolderAChange,
  onFolderBChange,
  onCompare,
  comparing,
}: ToolbarProps) {
  return (
    <div className="border-b border-clay-100 bg-cream flex gap-3 items-end px-4 py-3 flex-shrink-0">
      <FolderPicker label="Folder A — old" value={folderA} onChange={onFolderAChange} />
      <div className="text-clay-300 pb-2 select-none">→</div>
      <FolderPicker label="Folder B — new" value={folderB} onChange={onFolderBChange} />
      <button
        onClick={onCompare}
        disabled={!folderA || !folderB || comparing}
        className="px-6 py-2 rounded-md bg-terra text-white text-sm font-medium hover:bg-terra-hover disabled:opacity-40 disabled:cursor-not-allowed transition-colors whitespace-nowrap"
      >
        {comparing ? 'Comparing…' : 'Compare'}
      </button>
    </div>
  );
}
