<script setup>
import { ref, onMounted } from 'vue';
import { getDB } from '../../../../db/provider.js';

const privateChannels = ref([]);
const publicChannels = ref([]);
const activeChannel = ref(localStorage.getItem('active_channel') || 'general');

const showJoinModal = ref(false);
const showNewModal = ref(false);

const joinName = ref('');
const joinPassphrase = ref('');

const newName = ref('');
const newDisplayName = ref('');
const newVisibility = ref('public');
const newPassphrase = ref('');
const newPassphraseConfirm = ref('');

async function loadChannels() {
  try {
    const db = await getDB();
    const result = await db.getChannels();
    const all = result.map(c => ({
      id: c.id,
      name: c.name,
      displayName: c.displayName || c.name,
      visibility: c.visibility || 'private'
    }));
    privateChannels.value = all.filter(c => c.visibility !== 'public');
    publicChannels.value = all.filter(c => c.visibility === 'public');
  } catch (err) {
    console.error('Failed to load channels:', err);
  }
}

function selectChannel(name) {
  activeChannel.value = name;
  localStorage.setItem('active_channel', name);
  window.dispatchEvent(new CustomEvent('channel-changed', { detail: { channel: name } }));
}

async function joinChannel() {
  if (!joinName.value) return;
  try {
    const db = await getDB();
    await db.addChannel(joinName.value, joinName.value, 'private');
    joinName.value = '';
    joinPassphrase.value = '';
    showJoinModal.value = false;
    await loadChannels();
  } catch (err) {
    console.error('Failed to join channel:', err);
  }
}

async function createChannel() {
  if (!newName.value) return;
  if (newPassphrase.value !== newPassphraseConfirm.value) {
    alert('Passphrases do not match!');
    return;
  }
  try {
    const db = await getDB();
    await db.addChannel(newName.value, newDisplayName.value || newName.value, newVisibility.value);
    newName.value = '';
    newDisplayName.value = '';
    newPassphrase.value = '';
    newPassphraseConfirm.value = '';
    showNewModal.value = false;
    await loadChannels();
    selectChannel(newName.value);
  } catch (err) {
    console.error('Failed to create channel:', err);
  }
}

onMounted(() => {
  loadChannels();
});
</script>

<template>
    <div class="groups-sidebar">
      <!-- Header mit Buttons -->
      <div class="groups-header">
        <button class="btn btn-sm btn-default" @click="showJoinModal = true" title="Join group">
          <span class="entypo entypo-download"></span> Join
        </button>
        <button class="btn btn-sm btn-primary" @click="showNewModal = true" title="Create group">
          <span class="entypo entypo-plus"></span> New
        </button>
      </div>

      <!-- Private Channels -->
      <div class="groups-section-label">Private Channels</div>
      <ul class="list-group">
        <li 
          v-for="channel in privateChannels" 
          :key="channel.id"
          class="list-group-item"
          :class="{ active: activeChannel === channel.name }"
          @click="selectChannel(channel.name)"
          style="cursor: pointer;"
        >
            <span class="status-indicator status-gray"></span>
            <div class="media-body">
                <strong>{{ channel.displayName }}</strong>
                <p class="text-muted">Private group</p>
            </div>
        </li>
        <li v-if="privateChannels.length === 0" class="list-group-item text-muted">
          <div class="media-body">
            <strong>No private channels</strong>
            <p>Create one with "New"</p>
          </div>
        </li>
      </ul>

      <!-- Public Channels -->
      <div v-if="publicChannels.length > 0" class="groups-section-label">Öffentliche Gruppen</div>
      <ul v-if="publicChannels.length > 0" class="list-group">
        <li 
          v-for="channel in publicChannels" 
          :key="channel.id"
          class="list-group-item"
          :class="{ active: activeChannel === channel.name }"
          @click="selectChannel(channel.name)"
          style="cursor: pointer;"
        >
            <span class="status-indicator status-green"></span>
            <div class="media-body">
                <strong>{{ channel.displayName }}</strong>
                <p class="text-muted">Öffentlich · Klicken zum Beitreten</p>
            </div>
        </li>
      </ul>

      <div v-if="privateChannels.length === 0 && publicChannels.length === 0" class="text-muted" style="padding: 12px; text-align: center;">
        <p>Noch keine Gruppen.<br/>Erstelle eine mit "New" oder tritt einer privaten bei.</p>
      </div>

      <!-- Join Private Modal -->
      <div v-if="showJoinModal" class="modal-backdrop" @click.self="showJoinModal = false">
        <div class="modal-dialog">
          <div class="modal-content">
            <div class="modal-header">
              <button type="button" class="close" @click="showJoinModal = false">&times;</button>
              <h4 class="modal-title">Private Gruppe beitreten</h4>
            </div>
            <div class="modal-body">
              <p class="text-muted" style="margin-bottom: 12px;">Tritt einer privaten Gruppe bei. Du benötigst den Gruppennamen und die Passphrase (falls gesetzt).</p>
              <div class="form-group">
                <label>Gruppenname</label>
                <input type="text" class="form-control" v-model="joinName" placeholder="z.B. meine-gruppe" />
              </div>
              <div class="form-group">
                <label>Passphrase (optional)</label>
                <input type="password" class="form-control" v-model="joinPassphrase" placeholder="Passphrase der Gruppe" />
              </div>
            </div>
            <div class="modal-footer">
              <button type="button" class="btn btn-default" @click="showJoinModal = false">Abbrechen</button>
              <button type="button" class="btn btn-primary" @click="joinChannel">Beitreten</button>
            </div>
          </div>
        </div>
      </div>

      <!-- New Group Modal -->
      <div v-if="showNewModal" class="modal-backdrop" @click.self="showNewModal = false">
        <div class="modal-dialog">
          <div class="modal-content">
            <div class="modal-header">
              <button type="button" class="close" @click="showNewModal = false">&times;</button>
              <h4 class="modal-title">Neue Gruppe erstellen</h4>
            </div>
            <div class="modal-body">
              <div class="form-group">
                <label>Gruppenname</label>
                <input type="text" class="form-control" v-model="newName" placeholder="z.B. meine-gruppe" />
              </div>
              <div class="form-group">
                <label>Anzeigename</label>
                <input type="text" class="form-control" v-model="newDisplayName" placeholder="z.B. Meine coole Gruppe" />
              </div>
              <div class="form-group">
                <label>Sichtbarkeit</label>
                <select class="form-control" v-model="newVisibility">
                  <option value="public">Öffentlich (im Verzeichnis sichtbar)</option>
                  <option value="private">Privat (nur auf Einladung)</option>
                </select>
              </div>
              <div class="form-group">
                <label>Passphrase</label>
                <input type="password" class="form-control" v-model="newPassphrase" placeholder="Optionale Passphrase" />
              </div>
              <div class="form-group">
                <label>Passphrase bestätigen</label>
                <input type="password" class="form-control" v-model="newPassphraseConfirm" placeholder="Passphrase wiederholen" />
              </div>
            </div>
            <div class="modal-footer">
              <button type="button" class="btn btn-default" @click="showNewModal = false">Abbrechen</button>
              <button type="button" class="btn btn-primary" @click="createChannel">Erstellen</button>
            </div>
          </div>
        </div>
      </div>
    </div>
</template>

<style scoped>
.groups-header {
  display: flex;
  gap: 8px;
  padding: 8px;
  border-bottom: 1px solid var(--border-color, #ddd);
}
.groups-header button {
  flex: 1;
}
.modal-backdrop {
  position: fixed;
  top: 0; left: 0; right: 0; bottom: 0;
  background: rgba(0,0,0,0.5);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 1000;
}
.modal-dialog {
  width: 400px;
  max-width: 90%;
}
.modal-content {
  background: var(--bg-color, #fff);
  border-radius: 8px;
  box-shadow: 0 4px 12px rgba(0,0,0,0.3);
}
.modal-header, .modal-body, .modal-footer {
  padding: 12px 16px;
}
.modal-header {
  border-bottom: 1px solid var(--border-color, #ddd);
  display: flex;
  justify-content: space-between;
  align-items: center;
}
.modal-footer {
  border-top: 1px solid var(--border-color, #ddd);
  display: flex;
  justify-content: flex-end;
  gap: 8px;
}
.close {
  background: none;
  border: none;
  font-size: 1.5em;
  cursor: pointer;
}
.form-group {
  margin-bottom: 12px;
}
.form-group label {
  display: block;
  margin-bottom: 4px;
  font-weight: 600;
  font-size: 0.9em;
}
.form-control {
  width: 100%;
  padding: 6px 10px;
  border: 1px solid var(--border-color, #ccc);
  border-radius: 4px;
  background: var(--input-bg, #fff);
  color: var(--text-color, #333);
}
.groups-section-label {
  font-size: 0.75em;
  text-transform: uppercase;
  letter-spacing: 1px;
  padding: 8px 8px 4px;
  color: var(--text-muted, #888);
  font-weight: 700;
}
.status-indicator {
  display: inline-block;
  width: 10px;
  height: 10px;
  border-radius: 50%;
  margin-right: 8px;
  vertical-align: middle;
  flex-shrink: 0;
}
.status-green {
  background-color: #4caf50;
  box-shadow: 0 0 4px rgba(76, 175, 80, 0.5);
}
.status-gray {
  background-color: #9e9e9e;
}
.list-group-item {
  display: flex;
  align-items: center;
}
.list-group-item .media-body {
  flex: 1;
}
.list-group-item p {
  margin: 0;
  font-size: 0.85em;
}
</style>