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
  color-scheme: dark;
  --c-gray-100: 241 244 250;
  --c-gray-200: 226 231 240;
  --c-gray-300: 203 211 225;
  --c-gray-400: 168 178 197;
  --c-gray-500: 131 141 162;
  --c-gray-600: 104 113 134;
  --c-gray-700: 51 57 76;
  --c-gray-800: 36 41 56;
  --c-gray-900: 24 28 40;
  --c-normal: 200 200 200;
  --c-magic: 136 136 255;
  --c-rare: 255 255 119;
  --c-unique: 214 128 64;
  --c-fire: 240 80 80;
  --c-cold: 90 173 255;
  --c-lightning: 255 236 80;
  --c-accent: 165 160 255;

  --glass-bg: linear-gradient(
    145deg,
    rgba(36, 41, 58, 0.97),
    rgba(20, 24, 35, 0.97)
  );
  --glass-border: rgba(255, 255, 255, 0.08);
  --glass-shadow:
    0 24px 60px -16px rgba(0, 0, 0, 0.8), 0 2px 6px rgba(0, 0, 0, 0.4),
    inset 0 1px 0 rgba(255, 255, 255, 0.06);
  --card-bg: rgba(255, 255, 255, 0.04);
  --card-border: rgba(255, 255, 255, 0.08);
  --card-shadow: 0 8px 24px -12px rgba(0, 0, 0, 0.6);
  --soft: rgba(255, 255, 255, 0.06);
  --soft-strong: rgba(255, 255, 255, 0.1);
  --divider: rgba(255, 255, 255, 0.08);
  --heading: linear-gradient(90deg, #c7d2fe, #a5b4fc 55%, #c4b5fd);
  --btn-bg: rgba(255, 255, 255, 0.06);
  --btn-bg-hover: rgba(255, 255, 255, 0.12);
  --btn-border: rgba(255, 255, 255, 0.12);
  --btn-primary-bg: #e8ebf5;
  --btn-primary-bg-hover: #ffffff;
  --btn-primary-fg: #161a26;
  --active-glow: 0 4px 14px -6px rgba(0, 0, 0, 0.7);
  --scrollbar: rgba(255, 255, 255, 0.18);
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

  --glass-bg: linear-gradient(
    145deg,
    rgba(250, 251, 254, 0.97),
    rgba(229, 234, 244, 0.96)
  );
  --glass-border: rgba(255, 255, 255, 0.9);
  --glass-shadow:
    0 24px 60px -16px rgba(15, 23, 42, 0.55), 0 2px 6px rgba(15, 23, 42, 0.12),
    inset 0 1px 0 #fff;
  --card-bg: rgba(255, 255, 255, 0.55);
  --card-border: rgba(255, 255, 255, 0.95);
  --card-shadow:
    0 8px 24px -12px rgba(15, 23, 42, 0.25), inset 0 1px 0 #fff;
  --soft: rgba(255, 255, 255, 0.6);
  --soft-strong: #fff;
  --divider: rgba(148, 163, 184, 0.25);
  --heading: linear-gradient(90deg, #312e81, #4f46e5 55%, #7c6cf0);
  --btn-bg: rgba(255, 255, 255, 0.75);
  --btn-bg-hover: #fff;
  --btn-border: rgba(203, 213, 225, 0.8);
  --btn-primary-bg: #1e2130;
  --btn-primary-bg-hover: #2b2f45;
  --btn-primary-fg: #fff;
  --active-glow: 0 4px 14px -6px rgba(79, 70, 229, 0.45);
  --scrollbar: rgba(110, 119, 139, 0.35);
}

.font-ui {
  font-family: "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif;
}

/* frosted-glass surfaces */
.glass-panel,
.widget-default-style {
  background: var(--glass-bg);
  border: 1px solid var(--glass-border);
  border-radius: 1.5rem;
  box-shadow: var(--glass-shadow);
}

/* widgets are smaller than full windows */
.widget-default-style {
  border-radius: 1rem;
}

.glass-card {
  background: var(--card-bg);
  border: 1px solid var(--card-border);
  border-radius: 1.25rem;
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
  border-radius: 9999px;
}

input[type="number"]::-webkit-inner-spin-button,
input[type="number"]::-webkit-outer-spin-button {
  -webkit-appearance: none;
}

.btn,
.btn-primary {
  @apply px-4 py-2 rounded-full leading-none;
  font-size: 0.7rem;
  font-weight: 600;
  letter-spacing: 0.06em;
  text-transform: uppercase;
  transition:
    background 0.15s,
    box-shadow 0.15s;
}

.btn {
  @apply text-gray-200;
  background: var(--btn-bg);
  border: 1px solid var(--btn-border);

  &:hover {
    background: var(--btn-bg-hover);
  }
}

.btn-primary {
  color: var(--btn-primary-fg);
  background: var(--btn-primary-bg);
  box-shadow: 0 6px 16px -6px rgba(15, 23, 42, 0.6);

  &:hover {
    background: var(--btn-primary-bg-hover);
  }
}

.btn-round {
  @apply w-8 h-8 rounded-full flex items-center justify-center text-gray-500;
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
