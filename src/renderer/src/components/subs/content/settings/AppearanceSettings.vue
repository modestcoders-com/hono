<script setup>
import { ref } from 'vue'
import { preferredTheme, rememberTheme } from '../../../../services/theme.js'

const theme = ref(preferredTheme())

function chooseTheme(value) {
  theme.value = rememberTheme(value)
}
</script>

<template>
  <section class="settings-block">
    <h4>Darstellung</h4>
    <p class="settings-note">
      Die dunkle Palette stammt aus dem alten nuez-Client. Beim ersten Start
      entscheidet die Systemeinstellung.
    </p>

    <div class="settings-row">
      <label>Theme</label>
      <div class="theme-switch">
        <button
          class="btn btn-default"
          :class="{ active: theme === 'light' }"
          @click="chooseTheme('light')"
        >
          <span class="icon icon-light-up" /> Hell
        </button>
        <button
          class="btn btn-default"
          :class="{ active: theme === 'dark' }"
          @click="chooseTheme('dark')"
        >
          <span class="icon icon-moon" /> Dunkel
        </button>
      </div>
    </div>
  </section>
</template>
