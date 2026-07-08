/** @type {import('tailwindcss').Config} */
export default {
  content: [
    "./index.html",
    "./src/**/*.{js,ts,jsx,tsx}",
  ],
  theme: {
    extend: {
      colors: {
        // Warm, human palette in the spirit of Anthropic's graphic language:
        // an ivory/cream canvas, warm neutral greys (never cold slate, never
        // pure black), and a clay/terracotta accent. Contrast stays gentle.
        cream: {
          DEFAULT: '#faf9f5', // app canvas — warm off-white
          100: '#f5f3ec',     // subtle bands / toolbars
          200: '#efece2',     // hover fills
        },
        // Warm neutral scale for text, borders, muted UI.
        clay: {
          100: '#eae6dc', // hairline borders
          200: '#ddd8ca', // stronger borders
          300: '#c3bcab', // disabled / faint
          400: '#9a9282', // muted labels
          500: '#79715f', // secondary text
          600: '#5c5648', // body
          700: '#413d34', // strong text
          800: '#2b2823', // headings — warm near-black, not #000
        },
        // Brand accent — terracotta. The one warm signature colour; used for the
        // active tab, primary button, links, focus. Off the diff semantics.
        terra: {
          DEFAULT: '#c15f3c',
          hover: '#a94e2f',
          soft: '#f6ece5', // faint wash for selected/hover backgrounds
        },
        // Diff semantic colours (unchanged — these carry meaning, not style).
        shtuka: {
          added: '#e6ffec',
          'added-strong': '#abf2bc',
          deleted: '#ffeef0',
          'deleted-strong': '#ff9b9b',
          modified: '#fff8c5',
          'modified-strong': '#fae17d',
        },
      },
      fontFamily: {
        sans: ['Inter', 'Helvetica Neue', 'Arial', 'system-ui', 'sans-serif'],
        mono: ['SF Mono', 'Menlo', 'Monaco', 'Consolas', 'monospace'],
      },
      borderRadius: {
        DEFAULT: '5px',
        md: '7px',
        lg: '10px',
      },
    },
  },
  plugins: [],
}
