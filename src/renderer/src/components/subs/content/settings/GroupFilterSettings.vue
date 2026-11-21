<script setup>
import { ref } from 'vue'
import { errorText } from '../../../../services/api.js'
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
    notify(`Ausgeblendet: ${pattern}`)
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
    <h4>Ausgeblendete Gruppen</h4>
    <p class="settings-note">
      Im Usenet ist das Verzeichnis ungefiltert – auch Gruppen mit Namen, die man
      nicht lesen will. Muster mit <code>*</code> und <code>?</code> arbeiten wie
      Wildcards: <code>alt.*</code> blendet den ganzen Zweig aus.
    </p>

    <div class="group-search">
      <input
        v-model="blockInput"
        class="form-control"
        type="text"
        placeholder="alt.beispiel oder *muster*"
        @keydown.enter.prevent="addBlock"
      />
      <button class="btn btn-default" @click="addBlock">
        <span class="icon icon-eye" /> Ausblenden
      </button>
    </div>

    <ul class="blocked-list">
      <li v-for="pattern in session.blocked" :key="pattern" class="blocked-item">
        <span>{{ pattern }}</span>
        <button class="icon icon-cancel" title="Wieder einblenden" @click="dropBlock(pattern)" />
      </li>
      <li v-if="session.blocked.length === 0" class="relay-empty">
        Keine ausgeblendeten Gruppen.
      </li>
    </ul>
  </section>
</template>
