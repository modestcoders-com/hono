<script setup>
import { fail } from '../../../../stores/session.js'
import { setTransport, session } from '../../../../stores/session.js'
import { errorText } from '../../../../services/api.js'

async function choose(next) {
  if (session.transport === next) return
  try {
    await setTransport(next)
  } catch (error) {
    fail(errorText(error))
  }
}
</script>

<template>
  <div class="transport-switch">
    <div class="side-heading">Transport</div>
    <p class="transport-note">
      Immer nur einer aktiv. Beim Wechsel wird die andere Verbindung getrennt.
    </p>

    <label class="transport-option" :class="{ active: session.transport === 'nostr' }">
      <input
        type="radio"
        name="transport"
        value="nostr"
        :checked="session.transport === 'nostr'"
        @change="choose('nostr')"
      />
      <span class="transport-label">
        <strong>Nostr</strong>
        <small>eigene Identität, Relais</small>
      </span>
      <span class="transport-mark">Standard</span>
    </label>

    <label class="transport-option" :class="{ active: session.transport === 'usenet' }">
      <input
        type="radio"
        name="transport"
        value="usenet"
        :checked="session.transport === 'usenet'"
        @change="choose('usenet')"
      />
      <span class="transport-label">
        <strong>Usenet</strong>
        <small>Newsgroups über NNTP</small>
      </span>
    </label>
  </div>
</template>
