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

.font-ui {
  font-family: "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif;
}

/* light frosted-glass theme */
.glass-panel,
.widget-default-style {
  background: linear-gradient(
    145deg,
    rgba(250, 251, 254, 0.97),
    rgba(229, 234, 244, 0.96)
  );
  border: 1px solid rgba(255, 255, 255, 0.9);
  border-radius: 1.5rem;
  box-shadow:
    0 24px 60px -16px rgba(15, 23, 42, 0.55),
    0 2px 6px rgba(15, 23, 42, 0.12),
    inset 0 1px 0 #fff;
}

/* widgets are smaller than full windows */
.widget-default-style {
  border-radius: 1rem;
}

.glass-card {
  background: rgba(255, 255, 255, 0.55);
  border: 1px solid rgba(255, 255, 255, 0.95);
  border-radius: 1.25rem;
  box-shadow:
    0 8px 24px -12px rgba(15, 23, 42, 0.25),
    inset 0 1px 0 #fff;
}

.text-gradient {
  background: linear-gradient(90deg, #312e81, #4f46e5 55%, #7c6cf0);
  -webkit-background-clip: text;
  background-clip: text;
  color: transparent;
}

.table-stripped tbody tr:nth-child(odd) {
  background: rgba(225, 230, 239, 0.6);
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
  background: rgba(110, 119, 139, 0.35);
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
  background: rgba(255, 255, 255, 0.75);
  border: 1px solid rgba(203, 213, 225, 0.8);

  &:hover {
    background: #fff;
  }
}

.btn-primary {
  color: #fff;
  background: #1e2130;
  box-shadow: 0 6px 16px -6px rgba(15, 23, 42, 0.6);

  &:hover {
    background: #2b2f45;
  }
}

.btn-round {
  @apply w-8 h-8 rounded-full flex items-center justify-center text-gray-500;
  transition: background 0.15s;

  &:hover {
    @apply text-gray-100;
    background: rgba(255, 255, 255, 0.8);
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
