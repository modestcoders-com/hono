<script setup>
import { ref, onMounted } from 'vue'
import { getDB } from '../../../../db/provider.js'
import StdAvatar from '@renderer/assets/avatar/male.png'

const standard = StdAvatar
const channels = ref([])
const selectedFile = ref(null)
const highlighted = ref(false)
const base = ref(false)
const tor = ref({ path: '', cluster: '', user: '', pass: '', name: '' })
const storedTab = ref('')
const slideVal = ref(0)
const account = ref('')
const avatar = ref('')
const mail = ref('')
const hostId = ref('')

onMounted(async () => {
  // User-Daten aus DB laden
  try {
    const db = await getDB()
    const user = await db.getUser()
    if (user) {
      account.value = user.account || ''
      avatar.value = user.avatar || ''
      mail.value = user.mail || ''
      hostId.value = user.hostId || ''
    }
    
    // Channels aus DB laden
    const chans = await db.getChannels()
    channels.value = chans.map(c => ({ term: c.name, display: c.displayName }))
    
    // Settings laden
    const settings = await db.getSettings()
    if (settings) {
      tor.value.path = settings.tracker1 || ''
      tor.value.cluster = settings.tracker2 || ''
    }
  } catch (err) {
    console.error('Failed to load settings:', err)
  }
  
  activate(storedTab.value)
})

function activate(chantab) {
  localStorage.setItem('active_phrase_tab', chantab)
  storedTab.value = localStorage.getItem('active_phrase_tab')
  if (channels.value.length < 1) return
  channels.value.forEach((chan) => {
    let val = ''
    if (chan.term === 'hono official') val = localStorage.getItem('_honoKey') || ''
    else val = localStorage.getItem('_phrase_' + chan.term) || ''
    const el = document.getElementById(chan.term + '-textarea')
    if (el) el.value = val
  })
}

function changeAvatar(event) {
  selectedFile.value = event.target.files[0]
  if (!selectedFile.value) return

  const reader = new FileReader()
  reader.onload = (e) => {
    const img = new Image()
    img.onload = () => {
      const canvas = document.createElement('canvas')
      const ctx = canvas.getContext('2d')
      const MAX_WIDTH = 128
      const MAX_HEIGHT = 128
      let width = img.width
      let height = img.height

      if (width > height) {
        if (width > MAX_WIDTH) { height *= MAX_WIDTH / width; width = MAX_WIDTH }
      } else {
        if (height > MAX_HEIGHT) { width *= MAX_HEIGHT / height; height = MAX_HEIGHT }
      }

      canvas.width = width
      canvas.height = height
      ctx.drawImage(img, 0, 0, width, height)
      avatar.value = canvas.toDataURL(selectedFile.value.type)
    }
    img.src = e.target.result
  }
  reader.readAsDataURL(selectedFile.value)
}

async function saveUserData() {
  if (!mail.value) {
    alert('Bitte gib deine Mail-Adresse ein.')
    return
  }
  
  // HostId generieren (nur beim ersten Mal)
  if (!hostId.value) {
    hostId.value = await generateHostId(mail.value)
  }
  
  try {
    const db = await getDB()
    
    // User speichern
    await db.saveUser({
      account: account.value,
      avatar: avatar.value,
      mail: mail.value,
      hostId: hostId.value
    })
    
    // Settings speichern
    await db.saveSettings({
      tracker1: tor.value.path,
      tracker2: tor.value.cluster
    })
    
    // Passphrases (vorerst noch in localStorage)
    if (channels.value.length > 0) {
      channels.value.forEach((chan) => {
        const textarea = document.getElementById(chan.term + '-textarea')
        if (textarea && chan.term !== 'hono official') {
          localStorage.setItem('_phrase_' + chan.term, textarea.value)
        }
      })
    }
    
    alert('Settings saved!')
  } catch (err) {
    console.error('Failed to save settings:', err)
    alert('Error saving settings: ' + (err?.message || err || 'unknown'))
  }
}

async function generateHostId(email) {
  const timestamp = Date.now().toString(36)
  const data = timestamp + email
  const hash = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(data))
  const hex = Array.from(new Uint8Array(hash)).map(b => b.toString(16).padStart(2, '0')).join('')
  return hex.substring(0, 16)
}

function sliding(chan) {
  const passphrase = chan + '-textarea'
  const el = document.getElementById(passphrase)
  if (el) el.value = ''
  const slider = document.getElementById(chan + '_passRange')
  if (!slider) return
  slideVal.value = slider.value
  const chars = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!§$%&()?*+#-^'
  let result = ''
  for (let i = 0; i < slideVal.value; i++) {
    result += chars.charAt(Math.floor(Math.random() * slideVal.value))
  }
  if (el) el.value = result
}

function converter(value) {
  return value.split('').map(c => c.charCodeAt(0).toString(16).padStart(2, '0')).join('')
}

function setProvider(mailStr) {
  const domain = mailStr.split('@')[1]
  if (!domain) return
  if (domain.includes('google')) {
    localStorage.setItem('_provider', 'https://mail.google.com')
  } else if (domain.includes('pm') || domain.includes('protonmail')) {
    localStorage.setItem('_provider', 'https://mail.protonmail.com')
  } else if (domain.includes('yahoo')) {
    localStorage.setItem('_provider', 'https://login.yahoo.com')
  } else {
    localStorage.setItem('_provider', 'https://mail.' + domain)
  }
}

function redirectMail() {
  const provider = localStorage.getItem('_provider')
  if (provider) window.open(provider, '_blank')
}

function setLocal(torData) {
  base.value = !base.value
}
</script>

<template>
      <div class="pane-group">
        <!-- Settings Sidebar -->
        <div class="pane-sm sidebar settings-sidebar">
          <h3 class="settings-title center">Settings</h3>
        </div>
        <!-- Settings Content -->
        <div class="pane settings-content">
          <form @submit.prevent="saveUserData">
            <!-- Avatar -->
            <div class="settings-section">
              <label for="imgUpload" class="settings-label">Avatar</label>
              <div class="settings-field">
                <input type="file" accept="image/*" class="inputfile hidden" id="imgUpload" @change="changeAvatar" />
                <img :src="avatar || standard" alt="avatar" width="48"
                  class="settings-avatar"
                  @mouseenter="highlighted = !highlighted"
                  @mouseleave="highlighted = !highlighted"
                  :style="highlighted ? 'box-shadow: 0 0 6px 6px rgba(255,255,255,.15)' : ''">
              </div>
            </div>

            <hr class="h-divider" />

            <!-- Account -->
            <div class="settings-section">
              <label for="account" class="settings-label">my Alias</label>
              <div class="settings-field">
                <input type="text" id="account" v-model="account" placeholder="Your display name" />
              </div>
            </div>
            <div class="settings-section">
              <label for="usermail" class="settings-label">my Mail</label>
              <div class="settings-field input-group">
                <input type="email" id="usermail" v-model="mail" placeholder="your@email.com" />
                <button type="button" class="btn-mail" @click="redirectMail" title="Open mail provider">✉</button>
              </div>
            </div>
            
            <!-- Host ID (read-only) -->
            <div class="settings-section" v-if="hostId">
              <label class="settings-label">my ID</label>
              <div class="settings-field">
                <input type="text" :value="hostId" readonly placeholder="Generated on save" />
              </div>
            </div>

            <hr class="h-divider" />

            <!-- Setup / Torrent -->
            <div class="settings-section">
              <label class="settings-label">Tracker</label>
              <div class="settings-field">
                <input type="text" v-model="tor.path" placeholder="wss://tracker.example.com" />
              </div>
            </div>
            <div class="settings-section">
              <label class="settings-label">Tracker (alt)</label>
              <div class="settings-field">
                <input type="text" v-model="tor.cluster" placeholder="wss://backup-tracker.example.com" />
              </div>
            </div>

            <hr class="h-divider" />

            <!-- Chat Settings / Encryption -->
            <div v-if="channels.length >= 1">
              <div class="settings-section" v-for="(chan, index) in channels" :key="index">
                <label class="settings-label">{{ chan.display || chan.term }}</label>
                <div class="settings-field" style="width:40%;">
                  <textarea rows="3" :id="chan.term + '-textarea'" placeholder="Passphrase for {{ chan.term }}" style="resize:none; width:40%;"></textarea>
                  <div class="passphrase-tools">
                    <input type="range" min="0" max="256" step="4" @change="sliding(chan.term)" :id="chan.term + '_passRange'" />
                    <span class="slide-label">Length: {{ slideVal }}</span>
                  </div>
                </div>
              </div>
              <hr class="h-divider" />
            </div>

            <!-- Save -->
            <div class="settings-section">
              <label class="settings-label"></label>
              <div class="settings-field">
                <button type="submit" class="btn btn-setting">
                  {{ account ? 'save' : 'create' }}
                </button>
              </div>
            </div>
          </form>
        </div>
      </div>
</template>
