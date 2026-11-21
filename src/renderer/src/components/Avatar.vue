<script setup>
defineProps({
  src: { type: String, default: '' },
  size: { type: Number, default: 40 },
  alt: { type: String, default: '' },
})
</script>

<template>
  <img
    v-if="src"
    :src="src"
    :alt="alt"
    :width="size"
    :height="size"
    class="avatar"
    :class="{ 'avatar-round': true }"
  />
  <svg
    v-else
    class="avatar avatar-round avatar-placeholder"
    :width="size"
    :height="size"
    viewBox="0 0 64 64"
    role="img"
    :aria-label="alt || 'Standardavatar'"
  >
    <circle cx="32" cy="32" r="32" class="avatar-bg" />
    <circle cx="32" cy="24" r="11" class="avatar-fg" />
    <path d="M10 60c0-11.5 9.9-20 22-20s22 8.5 22 20z" class="avatar-fg" />
  </svg>
</template>

<style scoped>
.avatar {
  display: inline-block;
  flex: none;
  vertical-align: middle;
}

.avatar-round {
  border-radius: 50%;
}

.avatar-bg {
  fill: var(--hono-avatar-bg, #e4e4e4);
}

.avatar-fg {
  fill: var(--hono-avatar-fg, #b4b4b4);
}
</style>
