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
  border-bottom: 1px solid rgba(148, 163, 184, 0.25);
  background: rgba(255, 255, 255, 0.45);

  button {
    @apply px-2 py-1 rounded-full font-semibold;
    transition: background 0.15s;

    &:hover {
      @apply text-gray-100;
      background: rgba(255, 255, 255, 0.85);
    }

    &.close {
      @apply w-7 h-7 p-0;
    }

    &.close:hover {
      @apply text-red-600;
      background: rgba(254, 226, 226, 0.9);
    }
  }
}
</style>
