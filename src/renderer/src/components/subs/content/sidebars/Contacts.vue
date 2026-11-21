<script setup>
import { onMounted, watch } from 'vue'
import Avatar from '../../../Avatar.vue'
import { loadContacts, openView, selectContact, session } from '../../../../stores/session.js'

onMounted(loadContacts)
watch(() => session.transport, loadContacts)
watch(() => session.posts.length, loadContacts)
</script>

<template>
  <div class="contacts-sidebar">
    <div class="side-heading">Kontakte</div>

    <div v-if="session.transport !== 'nostr'" class="empty-state pad">
      <strong>Kontakte gehören zu Nostr</strong>
      <p>Im Usenet ist der Absender eine Mailadresse, kein Profil.</p>
      <button class="btn btn-default btn-mini" @click="openView('settings')">
        Transport wechseln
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
        <Avatar :src="contact.avatar" :size="32" :alt="contact.name || 'Kontakt'" />
        <div class="media-body">
          <strong>{{ contact.name || contact.address.slice(0, 12) }}</strong>
          <p>{{ contact.is_self ? 'ich' : (contact.about || 'Nostr') }}</p>
        </div>
      </li>

      <li v-if="!session.contacts.length" class="list-group-item empty-state">
        <div class="media-body">
          <strong>Noch keine Kontakte</strong>
          <p>
            Hier erscheinen nur Menschen, die in deinen Gruppen geschrieben haben.
            Fremde Profile von öffentlichen Relais werden nicht übernommen.
          </p>
        </div>
      </li>
    </ul>
  </div>
</template>
