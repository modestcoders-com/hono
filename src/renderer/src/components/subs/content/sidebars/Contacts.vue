<script setup>
import { computed, onMounted, watch } from 'vue'
import Avatar from '../../../Avatar.vue'
import { t } from '../../../../i18n/index.js'
import { dmThreads, loadContacts, openDm, openView, session } from '../../../../stores/session.js'

// Der eigene Eintrag wäre nur eine Karte zu sich selbst: eine DM an den
// eigenen Schlüssel ist kein sinnvoller Chat (und kollidiert mit der
// persönlichen Seite). Das eigene Profil steht in der Home-Seitenleiste.
const people = computed(() => session.contacts.filter(contact => !contact.is_self))

onMounted(loadContacts)
watch(() => session.transport, loadContacts)
watch(() => session.posts.length, loadContacts)

/// Chat mit einem Kontakt öffnen. Der Kanalname ist der Pubkey.
async function chat(contact) {
  await openDm(contact.address, contact.name || null)
}

/// Laufenden Chat anklicken (Name ist der Pubkey, Anzeigename kommt aus dem Kanal).
async function resume(thread) {
  await openDm(thread.name, thread.display_name)
}

/// Verkürzte Kennung für die Karte: Anfang und Ende, dazwischen Punkte.
function shortAddress(address) {
  if (!address) return ''
  return address.length > 16 ? `${address.slice(0, 10)}…${address.slice(-4)}` : address
}
</script>

<template>
  <div class="contacts-sidebar">
    <div class="side-heading">{{ t('contacts.heading') }}</div>

    <div v-if="session.transport !== 'nostr'" class="empty-state pad">
      <strong>{{ t('contacts.belongsToNostr') }}</strong>
      <p>{{ t('contacts.usenetNote') }}</p>
      <button class="btn btn-default btn-mini" @click="openView('settings')">
        {{ t('contacts.switchTransport') }}
      </button>
    </div>

    <template v-else>
      <ul class="list-group">
      <li
        v-for="contact in people"
        :key="contact.address"
        class="list-group-item contact-item contact-card"
        @click="chat(contact)"
      >
        <Avatar :src="contact.avatar" :size="40" :alt="contact.name || t('contacts.avatarAlt')" />
        <div class="media-body">
          <div class="contact-name-row">
            <strong>{{ contact.name || shortAddress(contact.address) }}</strong>
          </div>
          <p v-if="contact.name" class="contact-id" :title="contact.address">
            {{ shortAddress(contact.address) }}
          </p>
          <p v-if="contact.about" class="contact-about">{{ contact.about }}</p>
        </div>
        <span class="icon icon-mail" :title="t('contacts.startChat')" />
      </li>

      <li v-if="!people.length" class="list-group-item empty-state">
        <div class="media-body">
          <strong>{{ t('contacts.none') }}</strong>
          <p>{{ t('contacts.noneText') }}</p>
        </div>
      </li>
      </ul>

      <template v-if="dmThreads.length">
        <div class="side-heading">{{ t('contacts.chats') }}</div>
        <ul class="list-group">
          <li
            v-for="thread in dmThreads"
            :key="thread.id"
            class="list-group-item contact-item"
            :class="{ active: session.activeChannelId === thread.id }"
            @click="resume(thread)"
          >
            <span class="icon icon-mail" />
            <div class="media-body">
              <strong>{{ thread.display_name }}</strong>
              <p>{{ t('contacts.chatHint') }}</p>
            </div>
          </li>
        </ul>
      </template>
    </template>
  </div>
</template>
