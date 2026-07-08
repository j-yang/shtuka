import { useState } from 'react';
import { SelectFolder } from '../../wailsjs/go/main/App';

interface FolderPickerProps {
  label: string;
  value: string;
  onChange: (path: string) => void;
}

export function FolderPicker({ label, value, onChange }: FolderPickerProps) {
  const [picking, setPicking] = useState(false);

  const handlePick = async () => {
    setPicking(true);
    try {
      const path = await SelectFolder(label);
      if (path) {
        onChange(path);
      }
    } catch (e) {
      console.error('Folder pick error:', e);
    } finally {
      setPicking(false);
    }
  };

  return (
    <div className="flex-1 min-w-0">
      <label className="eyebrow block text-clay-400 mb-1.5">{label}</label>
      <div className="flex rounded-md overflow-hidden border border-clay-200 bg-white focus-within:border-terra focus-within:ring-1 focus-within:ring-terra">
        <input
          type="text"
          value={value}
          readOnly
          placeholder="Select a folder…"
          className="flex-1 min-w-0 px-3 py-2 text-sm font-mono bg-white text-clay-700 focus:outline-none"
        />
        <button
          onClick={handlePick}
          disabled={picking}
          className="px-4 py-2 bg-cream-100 text-clay-600 text-xs font-semibold border-l border-clay-200 hover:bg-cream-200 disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
        >
          {picking ? '…' : 'Browse'}
        </button>
      </div>
    </div>
  );
}
