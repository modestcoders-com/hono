<script setup>
import { onMounted, ref } from 'vue'
import { errorText } from '../../../../services/api.js'
import { fail, notify, saveAnnounceKey, session } from '../../../../stores/session.js'
import { t } from '../../../../i18n/index.js'

const value = ref('')
const saving = ref(false)

onMounted(() => {
  value.value = session.announceKey || ''
})

async function save() {
  saving.value = true
  try {
    await saveAnnounceKey(value.value)
    value.value = session.announceKey
    notify(t('announce.saved'))
  } catch (error) {
    fail(errorText(error))
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <section class="settings-block">
    <h4>{{ t('announce.title') }}</h4>
    <p class="settings-note">{{ t('announce.note') }}</p>

    <div class="settings-row">
      <label for="announce-key">{{ t('announce.label') }}</label>
      <input
        id="announce-key"
        v-model="value"
        type="text"
        :placeholder="t('announce.placeholder')"
      />
    </div>

    <div class="settings-actions">
      <button class="btn btn-primary" :disabled="saving" @click="save">
        {{ t('announce.save') }}
      </button>
    </div>
    <p class="settings-note">{{ t('announce.hint') }}</p>
  </section>
</template>
