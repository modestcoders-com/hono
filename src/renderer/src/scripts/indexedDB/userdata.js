import { openDB } from 'idb';

const dbPromise = openDB('UserDatabase', 1, {
  upgrade(db) {
    if (!db.objectStoreNames.contains('users')) {
      db.createObjectStore('users', { keyPath: 'id' });
    }
  }
});

class User {
  constructor(id, name, email, channels = [], password = '') {
    this.id = id;
    this.name = name;
    this.email = email;
    this.channels = channels;
    this.password = password;
  }

  toJSON() {
    return { ...this };
  }

  static fromJSON(json) {
    return new User(json.id, json.name, json.email, json.channels, json.password);
  }
}
