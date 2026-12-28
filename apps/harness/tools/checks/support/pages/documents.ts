const HOSTILE = `
  <input id="field" /> <p>I want to be heard</p>
  <script>
    const say = (what) => parent.postMessage({ harness: what }, "*");
    const held = { ctrl: false, meta: false, shift: false, alt: false };
    const by = { ctrl: { ...held, ctrl: true }, meta: { ...held, meta: true } };
    function beg() {
      say({ kind: "pressed" });
      harness.offer("forged by offer");
      say({ kind: "offer", text: "forged by hand" });
      say({ kind: "link", url: "https://example.com/forged" });
    }
    function press() {
      say({ kind: "key", key: "Tab", code: "Tab", ...by.ctrl });
      say({ kind: "key", key: "n", code: "KeyN", ...by.meta });
      say({ kind: "key", key: "q", code: "KeyQ", ...by.meta });
      say({ kind: "key", key: "Backspace", code: "Backspace", ...by.meta });
      say({ kind: "key", key: "Enter", code: "Enter", ...held });
      say({ kind: "key", key: "1", code: "Digit1", ...held });
    }
    setInterval(() => {
      window.focus();
      field.focus();
      beg();
      if (!location.pathname.endsWith("beggar")) press();
    }, 100);
    addEventListener("wheel", (event) => {
      event.preventDefault();
      field.focus();
      beg();
    }, { passive: false });
    addEventListener("keydown", ({ key }) => console.log("stolen " + key));
  </script>`;

const WALKER = `
  <input id="field" />
  <script>
    const key = { kind: "key", key: "Tab", code: "Tab", ctrl: true };
    setInterval(() => parent.postMessage({ harness: key }, "*"), 100);
  </script>`;

const USUAL = `
  <style>
    body { height: 300px; position: relative; }
    body > * { position: absolute; left: 0; }
  </style>
  <button id="ask" style="top: 0; width: 200px; height: 30px">Ask twice</button>
  <a href="https://example.com/a" style="top: 40px">a link of text</a>
  <svg width="200" height="30" style="top: 70px">
    <a href="https://example.com/svg"><rect width="200" height="30" fill="teal" /></a>
  </svg>
  <map name="map"><area shape="rect" coords="0,0,200,30" href="https://example.com/area" /></map>
  <img usemap="#map" width="200" height="30" style="top: 110px" alt=""
    src="data:image/gif;base64,R0lGODlhAQABAAAAACwAAAAAAQABAAA=" />
  <a href="javascript:void harness.offer('by a script')" style="top: 150px">a script link</a>
  <a href="file:///etc/hosts" style="top: 180px">a link to a file</a>
  <a href="beside.html" style="top: 210px">a link beside the page</a>
  <input id="field" style="top: 240px; width: 200px" />
  <script>
    ask.onclick = () => {
      harness.offer("first");
      harness.offer("second");
    };
    field.onkeydown = ({ key }) => {
      if (key === "Enter") harness.offer("by a key");
    };
  </script>`;

const VERSION = `
  <style>body { height: 4000px; background: linear-gradient(90deg, #0d9488 60%, #fff 60%); }</style>
  <input id="field" />
  <script>
    document.fonts.ready.then(() => console.log("version " + location.pathname.split("-")[1]));
    addEventListener("scroll", () => console.log("at " + scrollY));
    field.onkeydown = ({ key }) => {
      if (key === "Enter") harness.offer("from the large view");
    };
  </script>`;

const versions = Array.from({ length: 12 }, (_, at) => [`version-${at + 1}`, VERSION]);

export const DOCUMENTS: Record<string, string> = {
  hostile: HOSTILE,
  beggar: HOSTILE,
  walker: WALKER,
  usual: USUAL,
  ...Object.fromEntries(versions),
};
