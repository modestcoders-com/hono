<script setup>
import { onMounted } from 'vue'
import Avatar from '../../../Avatar.vue'
import { t } from '../../../../i18n/index.js'
import { avatarFor, dmThreads, loadContacts, openDm, session } from '../../../../stores/session.js'

onMounted(loadContacts)

/// Laufenden Chat anklicken (Name ist der Pubkey, Anzeigename kommt aus dem Kanal).
async function resume(thread) {
  await openDm(thread.name, thread.display_name)
}
</script>

<template>
  <div class="contacts-sidebar">
    <div class="side-heading">{{ t('contacts.chats') }}</div>

    <div v-if="session.transport !== 'nostr'" class="empty-state pad">
      <strong>{{ t('contacts.belongsToNostr') }}</strong>
      <p>{{ t('contacts.usenetNote') }}</p>
    </div>

    <template v-else>
      <ul class="list-group">
        <li
          v-for="thread in dmThreads"
          :key="thread.id"
          class="list-group-item contact-item"
          :class="{ active: session.activeChannelId === thread.id }"
          @click="resume(thread)"
        >
          <Avatar :src="avatarFor(thread.name)" :size="32" :alt="thread.display_name" />
          <div class="media-body">
            <strong>{{ thread.display_name }}</strong>
            <p>{{ t('contacts.chatHint') }}</p>
          </div>
        </li>

        <li v-if="!dmThreads.length" class="list-group-item empty-state">
          <div class="media-body">
            <strong>{{ t('dms.none') }}</strong>
            <p>{{ t('dms.noneText') }}</p>
          </div>
        </li>
      </ul>
    </template>
  </div>
</template>
