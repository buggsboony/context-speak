const USE_SUBMENU = true; //with false, it does not work :( 

const version = chrome.runtime.getManifest().version;
console.log(`Context Speak v${version} service worker loaded`);


const menuItems = {
  "context-speak-fr": {
    title: "Lire à voix haute (français)",
    language: "fr"
  },
  "context-speak-en": {
    title: "Read aloud (English)",
    language: "en"
  }
};


//2026-12-05 12:42:59
function createMenus() {
  chrome.contextMenus.removeAll(() => {
    const items = USE_SUBMENU
      ? Object.entries(menuItems)
      : [["context-speak-fr", menuItems["context-speak-fr"]]];

    for (const [id, item] of items) {
      chrome.contextMenus.create({
        id,
        title: item.title,
        contexts: ["selection"]
      });
    }
  });
}

chrome.runtime.onInstalled.addListener(createMenus);

chrome.contextMenus.onClicked.addListener((info) => {
  const languages = {
    "context-speak-fr": "fr",
    "context-speak-en": "en"
  };

  const language = languages[info.menuItemId];
  if (!language || !info.selectionText) return;
  console.log("Selected text:", info.selectionText); 
  chrome.runtime.sendNativeMessage(
    "org.context_speak.host",
    { text: info.selectionText, language },
    (response) => {
      if (chrome.runtime.lastError) {
        console.error(chrome.runtime.lastError.message);
        return;
      }

      console.log("Native host response:", response);
    }
  );
});




