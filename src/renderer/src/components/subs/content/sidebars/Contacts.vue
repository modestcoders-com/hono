<script setup>
import { onMounted, watch } from 'vue'
import Avatar from '../../../Avatar.vue'
import { t } from '../../../../i18n/index.js'
import { dmThreads, loadContacts, openDm, openView, session } from '../../../../stores/session.js'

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
        v-for="contact in session.contacts"
        :key="contact.address"
        class="list-group-item contact-item contact-card"
        @click="chat(contact)"
      >
        <Avatar :src="contact.avatar" :size="36" :alt="contact.name || t('contacts.avatarAlt')" />
        <div class="media-body">
          <strong>{{ contact.name || contact.address.slice(0, 12) }}</strong>
          <p>{{ contact.is_self ? t('contacts.self') : (contact.about || t('contacts.startChat')) }}</p>
        </div>
        <span class="icon icon-mail" :title="t('contacts.startChat')" />
      </li>

      <li v-if="!session.contacts.length" class="list-group-item empty-state">
        <div class="media-body">
          <strong>{{ t('contacts.none') }}</strong>
          <p>{{ t('contacts.noneText') }}</p>
        </div>
      </li>
      <div v-if="dmThreads.length" class="side-heading">{{ t('contacts.chats') }}</div>
      <ul v-if="dmThreads.length" class="list-group">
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

      </ul>
    </template>
  </div>
</template>
