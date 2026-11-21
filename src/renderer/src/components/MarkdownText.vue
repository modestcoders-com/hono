<script setup>
import { computed } from 'vue'
import { renderMarkdown } from '../lib/markdown.js'

const props = defineProps({
  text: { type: String, default: '' },
})

// renderMarkdown escaped die Eingabe zuerst und erzeugt nur eigene Tags,
// deshalb ist v-html hier unbedenklich.
const html = computed(() => renderMarkdown(props.text))
</script>

<template>
  <div class="markdown" v-html="html" />
</template>
