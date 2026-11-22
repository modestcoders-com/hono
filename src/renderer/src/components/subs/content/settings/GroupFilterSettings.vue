<script setup>
import { ref } from 'vue'
import { errorText } from '../../../../services/api.js'
import { t } from '../../../../i18n/index.js'
import {
  blockGroup,
  fail,
  notify,
  session,
  unblockGroup,
} from '../../../../stores/session.js'

const blockInput = ref('')

async function addBlock() {
  const pattern = blockInput.value.trim()
  if (!pattern) return
  try {
    await blockGroup(pattern)
    blockInput.value = ''
    notify(t('filter.hidden', { pattern }))
  } catch (error) {
    fail(errorText(error))
  }
}

async function dropBlock(pattern) {
  try {
    await unblockGroup(pattern)
  } catch (error) {
    fail(errorText(error))
  }
}
</script>

<template>
  <section class="settings-block">
    <h4>{{ t('filter.title') }}</h4>
    <p class="settings-note">{{ t('filter.note') }}</p>

    <div class="group-search">
      <input
        v-model="blockInput"
        class="form-control"
        type="text"
        :placeholder="t('filter.placeholder')"
        @keydown.enter.prevent="addBlock"
      />
      <button class="btn btn-default" @click="addBlock">
        <span class="icon icon-eye" /> {{ t('filter.add') }}
      </button>
    </div>

    <ul class="blocked-list">
      <li v-for="pattern in session.blocked" :key="pattern" class="blocked-item">
        <span>{{ pattern }}</span>
        <button class="icon icon-cancel" :title="t('filter.remove')" @click="dropBlock(pattern)" />
      </li>
      <li v-if="session.blocked.length === 0" class="relay-empty">
        {{ t('filter.empty') }}
      </li>
    </ul>
  </section>
</template>
