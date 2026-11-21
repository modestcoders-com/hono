<script setup>
import Avatar from '../../../Avatar.vue'
import { openView, session } from '../../../../stores/session.js'
</script>

<template>
  <div class="profile-sidebar">
    <ul class="list-group">
      <li class="list-group-item profile-avatar-item">
        <Avatar :src="session.profile.avatar" :size="128" alt="Eigenes Profil" />
      </li>
      <li class="list-group-item">
        <div class="media-body profile-fields">
          <strong>{{ session.profile.alias || 'Kein Profil' }}</strong>
          <p v-if="session.profile.mail">{{ session.profile.mail }}</p>
          <p v-else class="muted">Noch keine Mailadresse hinterlegt.</p>
        </div>
      </li>
    </ul>
  </div>
  <hr />
</template>
