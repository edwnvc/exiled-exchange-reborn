<template>
  <div :class="$style.titlebar">
    <slot />
    <button @click="emit('click')" class="truncate">{{ title }}</button>
    <button
      @click.stop="emit('close')"
      tabindex="-1"
      :class="[$style.button, $style.close]"
      title="Close"
    >
      <i class="fas fa-times"></i>
    </button>
  </div>
</template>

<script setup lang="ts">
defineProps<{
  title?: string;
}>();

const emit = defineEmits<{
  (e: "click" | "close"): void;
}>();
</script>

<style lang="postcss" module>
.titlebar {
  @apply text-gray-400 px-2;
  display: flex;
  justify-content: space-between;
  align-items: center;
  height: 2.5rem;
  border-bottom: 1px solid var(--divider);
  background: var(--titlebar-bg);
  font-family: FontinSmallCaps, FrizQuadrataC, sans-serif;
  font-size: 1rem;

  button {
    @apply px-2 py-1;
    transition: background 0.15s;

    &:hover {
      @apply text-gray-100;
      background: var(--soft-strong);
    }

    &.close {
      @apply w-7 h-7 p-0;
    }

    &.close:hover {
      @apply text-red-600;
      background: rgb(239 68 68 / 0.15);
    }
  }
}
</style>
