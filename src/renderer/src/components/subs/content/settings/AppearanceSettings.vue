<script setup>
import { ref } from 'vue'
import { preferredTheme, rememberTheme } from '../../../../services/theme.js'
import { LOCALES, initLocale, locale, setLocale, t } from '../../../../i18n/index.js'

const theme = ref(preferredTheme())
const language = ref(locale.value || initLocale())

function chooseTheme(value) {
  theme.value = rememberTheme(value)
}

function chooseLanguage(code) {
  language.value = setLocale(code)
}
</script>

<template>
  <section class="settings-block">
    <h4>{{ t('appearance.title') }}</h4>
    <p class="settings-note">{{ t('appearance.note') }}</p>

    <div class="settings-row">
      <label>{{ t('appearance.theme') }}</label>
      <div class="theme-switch">
        <button
          class="btn btn-default"
          :class="{ active: theme === 'light' }"
          @click="chooseTheme('light')"
        >
          <span class="icon icon-light-up" /> {{ t('appearance.light') }}
        </button>
        <button
          class="btn btn-default"
          :class="{ active: theme === 'dark' }"
          @click="chooseTheme('dark')"
        >
          <span class="icon icon-moon" /> {{ t('appearance.dark') }}
        </button>
      </div>
    </div>

    <div class="settings-row">
      <label for="language">{{ t('appearance.language') }}</label>
      <select id="language" :value="language" @change="chooseLanguage($event.target.value)">
        <option v-for="entry in LOCALES" :key="entry.code" :value="entry.code">
          {{ entry.label }}
        </option>
      </select>
    </div>
    <p class="settings-note">{{ t('appearance.languageNote') }}</p>
  </section>
</template>
