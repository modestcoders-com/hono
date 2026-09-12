class IDB {
    constructor(){
        this.core  = indexedDB.open('core')
        this.posts = indexedDB.open('posts')
        this.pages = indexedDB.open('pages')
    }

    createNewDB(db){ indexedDB.open(db) }
}

export default IDB