import { useState } from 'react';
import { openUrl } from '@tauri-apps/plugin-opener';
import { BrandMark } from './BrandMark';

// A low-key "info" button in the header. Opens a small dialog crediting the
// author and the tate crate (the tree-algebra engine shtuka is built on),
// linking to its GitHub repo. Links open in the system browser via the opener
// plugin; in a plain browser (dev) openUrl is absent, so we fall back to
// window.open.
const REPOS = {
  tate: 'https://github.com/j-yang/tate',
};

async function open(url: string) {
  try {
    await openUrl(url);
  } catch {
    window.open(url, '_blank');
  }
}

export function About() {
  const [show, setShow] = useState(false);

  return (
    <>
      <button
        onClick={() => setShow(true)}
        title="About shtuka"
        className="text-[11px] w-5 h-5 flex items-center justify-center rounded-full text-clay-400 hover:text-clay-800 hover:bg-clay-100 transition-colors"
        aria-label="About"
      >
        ⓘ
      </button>

      {show && (
        <div
          className="fixed inset-0 z-50 flex items-center justify-center bg-clay-800/20"
          onClick={() => setShow(false)}
        >
          <div
            className="bg-white border border-clay-200 rounded-lg shadow-lg w-[360px] p-5"
            onClick={e => e.stopPropagation()}
          >
            <div className="flex items-center gap-2 mb-3">
              <BrandMark size={20} />
              <span className="font-semibold text-sm tracking-tight text-clay-800">shtuka</span>
              <span className="eyebrow text-gray-400 ml-1">format-aware diff</span>
            </div>

            <p className="text-xs text-gray-600 leading-relaxed mb-3">
              Created by <span className="font-medium text-clay-800">Jimmy Yang</span>.
            </p>

            <p className="text-xs text-gray-500 leading-relaxed">
              Built on{' '}
              <button
                onClick={() => open(REPOS.tate)}
                className="text-terra hover:underline font-medium"
              >
                tate
              </button>
              , a tree-algebra diff engine.
            </p>

            <div className="flex justify-end mt-4">
              <button
                onClick={() => setShow(false)}
                className="px-3 py-1.5 text-xs font-medium text-gray-600 rounded-md hover:bg-gray-100"
              >
                Close
              </button>
            </div>
          </div>
        </div>
      )}
    </>
  );
}
