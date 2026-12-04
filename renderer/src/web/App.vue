<template>
  <div id="app" class="text-sm font-ui">
    <OverlayWindow />
  </div>
</template>

<script setup lang="ts">
import OverlayWindow from "./overlay/OverlayWindow.vue";
</script>

<style lang="postcss">
@import url("@fortawesome/fontawesome-free/css/all.min.css");
@import url("animate.css/animate.css");
@import url("../assets/font.css");
@tailwind base;
@tailwind components;
@tailwind utilities;

/* Theme tokens. Colors are "r g b" so Tailwind opacity modifiers work. */
:root,
.theme-dark {
  /* PoE2 in-game look: warm near-black panels, bronze frames, parchment/gold text */
  color-scheme: dark;
  --c-gray-100: 246 232 200;
  --c-gray-200: 224 210 180;
  --c-gray-300: 202 186 152;
  --c-gray-400: 170 154 122;
  --c-gray-500: 140 126 100;
  --c-gray-600: 110 98 78;
  --c-gray-700: 54 45 33;
  --c-gray-800: 31 26 19;
  --c-gray-900: 13 11 8;
  --c-normal: 200 200 200;
  --c-magic: 136 136 255;
  --c-rare: 255 255 119;
  --c-unique: 214 128 64;
  --c-fire: 240 80 80;
  --c-cold: 90 173 255;
  --c-lightning: 255 236 80;
  --c-accent: 214 178 110;
  --c-accent-fg: 24 16 8;

  --glass-bg:
    radial-gradient(120% 50% at 50% 0%, rgba(84, 66, 40, 0.3), transparent 70%),
    linear-gradient(180deg, rgba(24, 20, 15, 0.985), rgba(10, 8, 6, 0.985));
  --glass-border: #7a6240;
  --glass-shadow:
    0 0 0 1px #000,
    0 0 0 3px #3b2f1e,
    0 0 0 4px #000,
    inset 0 0 0 1px #000,
    inset 0 0 0 2px rgba(160, 128, 74, 0.28),
    0 16px 34px -12px rgba(0, 0, 0, 0.95);
  --frame-corner: #c9a35c;
  --card-bg: rgba(0, 0, 0, 0.3);
  --card-border: rgba(160, 128, 74, 0.25);
  --card-shadow: inset 0 0 0 1px rgba(0, 0, 0, 0.6);
  --soft: rgb(var(--c-accent) / 0.1);
  --soft-strong: rgb(var(--c-accent) / 0.18);
  --surface-strong: rgba(0, 0, 0, 0.45);
  --divider: rgba(160, 128, 74, 0.28);
  --heading: linear-gradient(180deg, #fcecc4 0%, #dbb66c 55%, #9c7638 100%);
  --titlebar-bg: linear-gradient(180deg, #2b231a, #14100b);
  --btn-bg: linear-gradient(180deg, #2e271c 0%, #1a150f 55%, #110e0a 100%);
  --btn-bg-hover: linear-gradient(180deg, #403524 0%, #241d13 55%, #17120c 100%);
  --btn-fg: #e4cd98;
  --btn-border: #6e5a3a;
  --btn-border-hover: rgb(var(--c-accent) / 0.85);
  --btn-shadow:
    inset 0 0 0 1px #000,
    inset 0 1px 0 rgba(255, 232, 180, 0.1);
  --btn-primary-bg: linear-gradient(180deg, #a2501c 0%, #73320f 48%, #4b1d07 100%);
  --btn-primary-bg-hover: linear-gradient(180deg, #bd6224 0%, #873d13 48%, #58230a 100%);
  --btn-primary-fg: #f8e4b8;
  --btn-primary-border: #c9a35c;
  --menu-hover-bg: linear-gradient(90deg, rgb(var(--c-accent) / 0.16), rgb(var(--c-accent) / 0));
  --menu-active-bg: linear-gradient(180deg, #3b2f1f, #1f1810);
  --menu-active-border: rgb(var(--c-accent) / 0.7);
  --active-glow: none;
  --scrollbar: rgba(160, 128, 74, 0.45);
}

.theme-light {
  color-scheme: light;
  --c-gray-100: 27 32 48;
  --c-gray-200: 42 49 66;
  --c-gray-300: 59 67 86;
  --c-gray-400: 79 88 108;
  --c-gray-500: 110 119 139;
  --c-gray-600: 139 148 167;
  --c-gray-700: 225 230 239;
  --c-gray-800: 237 241 247;
  --c-gray-900: 246 248 252;
  --c-normal: 93 100 120;
  --c-magic: 76 90 224;
  --c-rare: 167 118 0;
  --c-unique: 176 90 26;
  --c-fire: 198 40 40;
  --c-cold: 31 122 214;
  --c-lightning: 166 134 0;
  --c-accent: 79 70 229;
  --c-accent-fg: 255 255 255;

  --glass-bg: linear-gradient(
    145deg,
    rgba(250, 251, 254, 0.97),
    rgba(229, 234, 244, 0.96)
  );
  --glass-border: rgba(255, 255, 255, 0.9);
  --glass-shadow:
    0 10px 28px -12px rgba(15, 23, 42, 0.45),
    inset 0 1px 0 #fff;
  --card-bg: rgba(255, 255, 255, 0.55);
  --card-border: rgba(255, 255, 255, 0.95);
  --card-shadow:
    0 8px 24px -12px rgba(15, 23, 42, 0.25), inset 0 1px 0 #fff;
  --soft: rgb(var(--c-accent) / 0.1);
  --soft-strong: rgb(var(--c-accent) / 0.16);
  --surface-strong: #fff;
  --divider: rgba(148, 163, 184, 0.25);
  --heading: linear-gradient(90deg, #312e81, #4f46e5 55%, #7c6cf0);
  --btn-bg: rgba(255, 255, 255, 0.75);
  --btn-bg-hover: rgb(var(--c-accent) / 0.14);
  --btn-border: rgba(203, 213, 225, 0.8);
  --btn-primary-bg: rgb(var(--c-accent) / 0.92);
  --btn-primary-bg-hover: rgb(var(--c-accent));
  --btn-primary-fg: rgb(var(--c-accent-fg));
  --active-glow: 0 4px 14px -6px rgba(79, 70, 229, 0.45);
  --scrollbar: rgba(110, 119, 139, 0.35);
  --frame-corner: transparent;
  --titlebar-bg: var(--card-bg);
  --btn-fg: rgb(var(--c-gray-200));
  --btn-border-hover: rgb(var(--c-accent) / 0.6);
  --btn-shadow: none;
  --btn-primary-border: transparent;
  --menu-hover-bg: rgb(var(--c-accent) / 0.14);
  --menu-active-bg: rgb(var(--c-accent) / 0.4);
  --menu-active-border: transparent;
}

/* price check stays plain black/neutral: the gold game palette is too strong for dense data */
.theme-dark #price-window {
  --c-gray-100: 242 242 242;
  --c-gray-200: 228 228 228;
  --c-gray-300: 208 208 208;
  --c-gray-400: 170 170 170;
  --c-gray-500: 136 136 136;
  --c-gray-600: 106 106 106;
  --c-gray-700: 46 46 46;
  --c-gray-800: 28 28 28;
  --c-gray-900: 8 8 8;
  --c-accent: 255 255 255;
  --c-accent-fg: 17 17 17;
  --glass-bg: linear-gradient(145deg, rgba(30, 30, 30, 0.98), rgba(18, 18, 18, 0.98));
  --glass-border: rgba(255, 255, 255, 0.08);
  --glass-shadow:
    0 10px 28px -12px rgba(0, 0, 0, 0.8),
    inset 0 1px 0 rgba(255, 255, 255, 0.05);
  --frame-corner: transparent;
  --card-bg: rgba(255, 255, 255, 0.04);
  --card-border: rgba(255, 255, 255, 0.08);
  --card-shadow: none;
  --soft: rgba(255, 255, 255, 0.1);
  --soft-strong: rgba(255, 255, 255, 0.18);
  --surface-strong: rgba(255, 255, 255, 0.1);
  --divider: rgba(255, 255, 255, 0.08);
  --heading: linear-gradient(90deg, #ffffff, #d4d4d4 60%, #a3a3a3);
  --titlebar-bg: rgba(255, 255, 255, 0.04);
  --btn-bg: rgba(255, 255, 255, 0.06);
  --btn-bg-hover: rgba(255, 255, 255, 0.16);
  --btn-fg: rgb(228 228 228);
  --btn-border: rgba(255, 255, 255, 0.12);
  --btn-border-hover: rgba(255, 255, 255, 0.5);
  --btn-shadow: none;
  --btn-primary-bg: rgba(255, 255, 255, 0.92);
  --btn-primary-bg-hover: #fff;
  --btn-primary-fg: #111;
  --btn-primary-border: transparent;
  --scrollbar: rgba(255, 255, 255, 0.18);
}

/* the game's own fonts (Fontin), small caps for titles, menus and buttons */
.font-ui {
  font-family: Fontin, FrizQuadrataC, "Segoe UI", system-ui, sans-serif;
}

/* game-style framed panels: bronze double border plus gold corner brackets */
.glass-panel,
.widget-default-style {
  position: relative;
  background: var(--glass-bg);
  border: 1px solid var(--glass-border);
  border-radius: 0;
  box-shadow: var(--glass-shadow);

  &::after {
    content: "";
    position: absolute;
    inset: 2px;
    pointer-events: none;
    z-index: 1;
    --k: linear-gradient(var(--frame-corner), var(--frame-corner));
    background:
      var(--k) top left / 12px 2px,
      var(--k) top left / 2px 12px,
      var(--k) top right / 12px 2px,
      var(--k) top right / 2px 12px,
      var(--k) bottom left / 12px 2px,
      var(--k) bottom left / 2px 12px,
      var(--k) bottom right / 12px 2px,
      var(--k) bottom right / 2px 12px;
    background-repeat: no-repeat;
  }
}

.glass-card {
  background: var(--card-bg);
  border: 1px solid var(--card-border);
  border-radius: 0;
  box-shadow: var(--card-shadow);
}

.text-gradient {
  background: var(--heading);
  -webkit-background-clip: text;
  background-clip: text;
  color: transparent;
}

.table-stripped tbody tr:nth-child(odd) {
  @apply bg-gray-700/60;
}

#app {
  height: 100vh;
  display: flex;
  flex-direction: column;
  /* align-items: center; */
  overflow: hidden;
  justify-content: space-between;

  :focus {
    outline: 0;
  }
}

.layout-column {
  display: flex;
  flex-direction: column;
  height: 100%;
}

::-webkit-scrollbar {
  width: 0.625rem;
}

::-webkit-scrollbar-track {
  background: transparent;
}

::-webkit-scrollbar-thumb {
  background: var(--scrollbar);
  border: 2px solid transparent;
  background-clip: padding-box;
}

/* game-style inset fields; box-shadow so sizes don't change */
.theme-dark
  :is(
    input:not([type="checkbox"], [type="radio"], [type="color"], [type="range"]),
    select,
    textarea
  ) {
  box-shadow:
    inset 0 0 0 1px rgba(122, 98, 64, 0.55),
    inset 0 1px 3px rgba(0, 0, 0, 0.7);

  &:focus {
    box-shadow:
      inset 0 0 0 1px rgb(var(--c-accent) / 0.85),
      inset 0 1px 3px rgba(0, 0, 0, 0.7);
  }
}

input[type="number"]::-webkit-inner-spin-button,
input[type="number"]::-webkit-outer-spin-button {
  -webkit-appearance: none;
}

/* opening animation: opacity + small transform only, GPU-composited */
.ui-enter {
  animation: ui-enter 0.18s cubic-bezier(0.2, 0.8, 0.2, 1) both;
}
@keyframes ui-enter {
  from {
    opacity: 0;
    transform: translateY(6px) scale(0.985);
  }
}

/* game-style buttons: dark bevelled plate with bronze border; primary is the orange "Play" plate */
.btn,
.btn-primary {
  @apply px-4 py-2 leading-none;
  font-family: FontinSmallCaps, FrizQuadrataC, sans-serif;
  font-size: 0.85rem;
  letter-spacing: 0.04em;
  box-shadow: var(--btn-shadow);
  transition:
    border-color 0.15s,
    color 0.15s,
    text-shadow 0.15s;
}

.btn {
  color: var(--btn-fg);
  background: var(--btn-bg);
  border: 1px solid var(--btn-border);

  &:hover {
    @apply text-gray-100;
    background: var(--btn-bg-hover);
    border-color: var(--btn-border-hover);
    text-shadow: 0 0 6px rgb(var(--c-accent) / 0.45);
  }
}

.btn-primary {
  color: var(--btn-primary-fg);
  background: var(--btn-primary-bg);
  border: 1px solid var(--btn-primary-border);

  &:hover {
    background: var(--btn-primary-bg-hover);
    text-shadow: 0 0 6px rgba(255, 210, 140, 0.55);
  }
}

.btn-round {
  @apply w-8 h-8 flex items-center justify-center text-gray-500;
  transition: background 0.15s;

  &:hover {
    @apply text-gray-100;
    background: var(--soft);
  }
}

.btn-icon {
  @apply text-xs text-gray-600;
}

@keyframes ring {
  0% {
    -webkit-transform: rotate(-15deg);
    -ms-transform: rotate(-15deg);
    transform: rotate(-15deg);
  }

  2% {
    -webkit-transform: rotate(15deg);
    -ms-transform: rotate(15deg);
    transform: rotate(15deg);
  }

  4% {
    -webkit-transform: rotate(-18deg);
    -ms-transform: rotate(-18deg);
    transform: rotate(-18deg);
  }

  6% {
    -webkit-transform: rotate(18deg);
    -ms-transform: rotate(18deg);
    transform: rotate(18deg);
  }

  8% {
    -webkit-transform: rotate(-22deg);
    -ms-transform: rotate(-22deg);
    transform: rotate(-22deg);
  }

  10% {
    -webkit-transform: rotate(22deg);
    -ms-transform: rotate(22deg);
    transform: rotate(22deg);
  }

  12% {
    -webkit-transform: rotate(-18deg);
    -ms-transform: rotate(-18deg);
    transform: rotate(-18deg);
  }

  14% {
    -webkit-transform: rotate(18deg);
    -ms-transform: rotate(18deg);
    transform: rotate(18deg);
  }

  16% {
    -webkit-transform: rotate(-12deg);
    -ms-transform: rotate(-12deg);
    transform: rotate(-12deg);
  }

  18% {
    -webkit-transform: rotate(12deg);
    -ms-transform: rotate(12deg);
    transform: rotate(12deg);
  }

  20% {
    -webkit-transform: rotate(0deg);
    -ms-transform: rotate(0deg);
    transform: rotate(0deg);
  }
}

.faa-ring {
  animation: ring 2s ease;
  transform-origin-x: 50%;
  transform-origin-y: 0px;
  transform-origin-z: initial;
}
</style>
