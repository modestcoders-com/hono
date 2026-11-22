<script setup>
import { onMounted, watch } from 'vue'
import Avatar from '../../../Avatar.vue'
import { t } from '../../../../i18n/index.js'
import { loadContacts, openView, selectContact, session } from '../../../../stores/session.js'

onMounted(loadContacts)
watch(() => session.transport, loadContacts)
watch(() => session.posts.length, loadContacts)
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

    <ul v-else class="list-group">
      <li
        v-for="contact in session.contacts"
        :key="contact.address"
        class="list-group-item contact-item"
        :class="{ active: session.selectedContact?.address === contact.address }"
        @click="selectContact(contact)"
      >
        <Avatar :src="contact.avatar" :size="32" :alt="contact.name || t('contacts.avatarAlt')" />
        <div class="media-body">
          <strong>{{ contact.name || contact.address.slice(0, 12) }}</strong>
          <p>{{ contact.is_self ? t('contacts.self') : (contact.about || 'Nostr') }}</p>
        </div>
      </li>

      <li v-if="!session.contacts.length" class="list-group-item empty-state">
        <div class="media-body">
          <strong>{{ t('contacts.none') }}</strong>
          <p>{{ t('contacts.noneText') }}</p>
        </div>
      </li>
    </ul>
  </div>
</template>
