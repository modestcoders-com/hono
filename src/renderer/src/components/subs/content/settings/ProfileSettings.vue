<script setup>
import { onMounted, ref } from 'vue'
import Avatar from '../../../Avatar.vue'
import { getDB } from '../../../../db/provider.js'
import { errorText } from '../../../../services/api.js'
import { fail, notify, publishProfile, saveProfile, session } from '../../../../stores/session.js'

const profile = ref({ alias: '', mail: '', avatar: '' })
const savingProfile = ref(false)

onMounted(async () => {
  const db = await getDB()
  profile.value = { ...(await db.getProfile()) }
})

async function saveProfileData() {
  savingProfile.value = true
  try {
    await saveProfile(profile.value)
    notify('Profil gespeichert')
  } catch (error) {
    fail(errorText(error))
  } finally {
    savingProfile.value = false
  }
}

/// Steckbrief als kind 0 auf die Relais: Name, Mail und Bild werden dadurch
/// für andere sichtbar.
async function publish() {
  if (!session.nostr.hasIdentity) {
    fail('Bitte zuerst im Nostr-Abschnitt eine Identität erzeugen')
    return
  }
  await saveProfile(profile.value)
  savingProfile.value = true
  try {
    await publishProfile()
  } finally {
    savingProfile.value = false
  }
}

function changeAvatar(event) {
  const file = event.target.files?.[0]
  if (!file) return

  const reader = new FileReader()
  reader.onload = e => {
    const image = new Image()
    image.onload = () => {
      const canvas = document.createElement('canvas')
      const context = canvas.getContext('2d')
      const max = 128
      let { width, height } = image

      if (width > height && width > max) {
        height *= max / width
        width = max
      } else if (height > max) {
        width *= max / height
        height = max
      }

      canvas.width = width
      canvas.height = height
      context.drawImage(image, 0, 0, width, height)
      profile.value.avatar = canvas.toDataURL(file.type)
    }
    image.src = e.target.result
  }
  reader.readAsDataURL(file)
}

function clearAvatar() {
  profile.value.avatar = ''
}
</script>

<template>
  <section class="settings-block">
    <h4>Profil</h4>
    <p class="settings-note">
      Alias und Mailadresse landen im <code>From</code>-Kopf deiner Beiträge.
    </p>

    <div class="settings-row">
      <label>Avatar</label>
      <label class="settings-avatar-wrap" for="avatar-file">
        <Avatar :src="profile.avatar" :size="64" alt="Avatar" />
        <span class="settings-avatar-hint">Bild wählen</span>
      </label>
      <button v-if="profile.avatar" class="btn btn-default" @click="clearAvatar">
        Entfernen
      </button>
      <input id="avatar-file" type="file" accept="image/*" class="hidden-file" @change="changeAvatar" />
    </div>

    <div class="settings-row">
      <label for="alias">Alias</label>
      <input id="alias" v-model="profile.alias" type="text" placeholder="Anzeigename" />
    </div>

    <div class="settings-row">
      <label for="mail">Mail</label>
      <input id="mail" v-model="profile.mail" type="email" placeholder="ich@example.org" />
    </div>

    <div class="settings-actions">
      <button class="btn btn-primary" :disabled="savingProfile" @click="saveProfileData">
        Profil speichern
      </button>
      <button class="btn btn-default" :disabled="savingProfile" @click="publish">
        <span class="icon icon-upload" /> Steckbrief veröffentlichen
      </button>
    </div>
    <p class="settings-note">
      „Speichern“ gilt nur für dieses Gerät. „Veröffentlichen“ schickt den Steckbrief
      als Nostr-Profil an deine Relais, damit andere dich finden können.
    </p>
  </section>
</template>
