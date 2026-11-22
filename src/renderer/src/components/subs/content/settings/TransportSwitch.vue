<script setup>
import { fail } from '../../../../stores/session.js'
import { setTransport, session } from '../../../../stores/session.js'
import { errorText } from '../../../../services/api.js'
import { t } from '../../../../i18n/index.js'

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
    <div class="side-heading">{{ t('transport.heading') }}</div>
    <p class="transport-note">{{ t('transport.note') }}</p>

    <label class="transport-option" :class="{ active: session.transport === 'nostr' }">
      <input
        type="radio"
        name="transport"
        value="nostr"
        :checked="session.transport === 'nostr'"
        @change="choose('nostr')"
      />
      <span class="transport-label">
        <strong>{{ t('transport.nostr') }}</strong>
        <small>{{ t('transport.nostrHint') }}</small>
      </span>
      <span class="transport-mark">{{ t('transport.default') }}</span>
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
        <strong>{{ t('transport.usenet') }}</strong>
        <small>{{ t('transport.usenetHint') }}</small>
      </span>
    </label>
  </div>
</template>
