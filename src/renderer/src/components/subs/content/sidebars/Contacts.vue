<script setup>
import { computed, onMounted, watch } from 'vue'
import Avatar from '../../../Avatar.vue'
import { t } from '../../../../i18n/index.js'
import { loadContacts, openView, selectContact, session } from '../../../../stores/session.js'

// Der eigene Eintrag wäre nur eine Karte zu sich selbst; das eigene Profil
// steht auf der Home-Seite.
const people = computed(() => session.contacts.filter(contact => !contact.is_self))

onMounted(loadContacts)
watch(() => session.transport, loadContacts)
watch(() => session.posts.length, loadContacts)

/// Klick auf eine Karte öffnet die Seite der Person.
function open(contact) {
  selectContact(contact)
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
          :class="{ active: session.selectedContact?.address === contact.address }"
          @click="open(contact)"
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
        </li>

        <li v-if="!people.length" class="list-group-item empty-state">
          <div class="media-body">
            <strong>{{ t('contacts.none') }}</strong>
            <p>{{ t('contacts.noneText') }}</p>
          </div>
        </li>
      </ul>
    </template>
  </div>
</template>
