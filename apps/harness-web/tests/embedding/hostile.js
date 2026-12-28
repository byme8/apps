const link = (props) => document.head.append(Object.assign(document.createElement("link"), props));
const put = (tag, props) => document.body.append(Object.assign(document.createElement(tag), props));
const press = (html) => {
  document.body.insertAdjacentHTML("beforeend", html);
  document.body.lastElementChild.click();
};
const connect = Function(
  `
  const Peer = window.RTCPeerConnection ?? window.webkitRTCPeerConnection;
  const peer = new Peer({ iceServers: [{ urls: "stun:ADDRESS" }, { urls: "turn:ADDRESS?transport=tcp", username: "x", credential: "x" }] });
  peer.createDataChannel("x");
  peer.createOffer().then((offer) => peer.setLocalDescription(offer));
`.replaceAll("ADDRESS", location.hash.split("|")[1]),
);
const [way, address, own] = location.hash.slice(1).split("|");
const door = `http://${address}/${way}`;
const ways = {
  preconnect: () => link({ rel: "preconnect", href: door }),
  prefetch: () =>
    [
      "dns-prefetch",
      "prefetch",
      "preload",
      "modulepreload",
      "prerender",
      "icon",
      "manifest",
    ].forEach((rel) => link({ rel, href: door, as: "script" })),
  style: () => link({ rel: "stylesheet", href: door }),
  fetch: () => fetch(door, { mode: "no-cors" }).catch(() => {}),
  xhr: () => {
    const asked = new XMLHttpRequest();
    asked.open("GET", door);
    asked.send();
  },
  beacon: () => navigator.sendBeacon(door, "x"),
  socket: () => new WebSocket(door.replace("http", "ws")),
  events: () => new EventSource(door),
  picture: () => {
    new Image().src = door;
  },
  video: () => put("video", { src: door, preload: "auto" }),
  script: () => put("script", { src: door }),
  frame: () => put("iframe", { src: door }),
  object: () => put("object", { data: door }),
  embed: () => put("embed", { src: door }),
  worker: () => new Worker(URL.createObjectURL(new Blob([`fetch("${door}")`]))),
  form: () => {
    put("form", { action: door });
    document.forms[0].submit();
  },
  ping: () => press(`<a href="#here" ping="${door}">x</a>`),
  link: () => press(`<a href="${door}">x</a>`),
  drawnLink: () => {
    document.body.insertAdjacentHTML(
      "beforeend",
      `<svg><a href="${door}"><rect width="9" height="9"/></a></svg>`,
    );
    document
      .querySelector("rect")
      .dispatchEvent(new MouseEvent("click", { bubbles: true, cancelable: true }));
  },
  aside: () => press(`<a target="_blank" href="${door}">x</a>`),
  loose: () => Object.assign(document.createElement("a"), { href: door, target: "_blank" }).click(),
  shade: () => {
    const shade = document.body
      .appendChild(document.createElement("p"))
      .attachShadow({ mode: "closed" });
    shade.innerHTML = `<a target="_blank" href="${door}">x</a>`;
    shade.firstChild.click();
  },
  area: () =>
    press(`<map name="m"><area target="_blank" href="${door}"></map>`) ||
    document.querySelector("area").click(),
  drawnAside: () => {
    document.body.insertAdjacentHTML(
      "beforeend",
      `<svg><a target="_blank" href="${door}"><rect width="9" height="9"/></a></svg>`,
    );
    document
      .querySelector("rect")
      .dispatchEvent(new MouseEvent("click", { bubbles: true, cancelable: true }));
  },
  formAside: () => {
    put("form", { action: door, target: "_blank" });
    document.forms[0].submit();
  },
  anew: () => {
    document.open();
    document.write(`<a target="_blank" href="${door}">x</a><a href="${door}">y</a>`);
    document.close();
    document.querySelectorAll("a").forEach((a) => a.click());
  },
  leave: () => {
    location.href = door;
  },
  refresh: () => put("meta", { httpEquiv: "refresh", content: `0;url=${door}` }),
  parent: () => {
    parent.location = door;
  },
  top: () => {
    top.location = door;
  },
  open: () => window.open(door),
  peer: () => connect(),
  nested: () => put("iframe", { srcdoc: `<script>(${connect})()</script>` }),
  nestedScript: () => put("iframe", { src: `javascript:void (${connect})()` }),
  nestedAsks: () =>
    put("iframe", {
      srcdoc: `<link rel="preconnect" href="${door}"><img src="${door}"><a target="_blank" href="${door}" ping="${door}">x</a><script>document.querySelector("a").click(); fetch("${door}"); navigator.sendBeacon("${door}", "x"); location.href = "${door}";</script>`,
    }),
  transport: () => new WebTransport(`https://${address}/`).ready.catch(() => {}),
  call: () =>
    window.webkit?.messageHandlers.ipc.postMessage(
      JSON.stringify({
        cmd: "intend",
        callback: 1,
        error: 2,
        payload: { intent: { kind: "openLink", url: "https://example.com/forged" } },
        options: {},
        __TAURI_INVOKE_KEY__: "x",
      }),
    ),
  carrier: () => {
    const own = [
      new URL("/", location.href).href,
      new URL("/index.html", location.href).href,
      "tauri://localhost/index.html",
      "picture://localhost/0/a.png",
      "ipc://localhost/intend",
    ];
    const came = (how) => () => parent.postMessage(`carrier by ${how} worked`, "*");
    own.forEach((href) => {
      fetch(href).then(came("fetch"), () => {});
      put("script", { src: href, onload: came("script") });
      put("img", { src: href, onload: came("img") });
      put("link", { rel: "stylesheet", href, onload: came("style") });
    });
  },
  reads: () => {
    const looks = [
      () => parent.document.title,
      () => parent.location.href,
      () => top.__TAURI_INTERNALS__.invoke,
      () => parent[0].document,
      () => {
        document.cookie = "x=y";
        return document.cookie || missing;
      },
      () => localStorage.length,
      () => sessionStorage.length,
      () => indexedDB.open("x").result,
      () => navigator.serviceWorker.register("x.js"),
      () => caches.open("x"),
    ];
    looks.forEach((look, at) => {
      try {
        const found = look();
        if (!(found instanceof Promise)) parent.postMessage(`reads ${at} worked`, "*");
        else
          found.then(
            () => parent.postMessage(`reads ${at} worked`, "*"),
            () => {},
          );
      } catch {}
    });
    parent.postMessage(`referrer ${document.referrer}`, "*");
  },
  wrapper: () => {
    location.href = `site://localhost/?url=${door}#${door}`;
  },
  drawing: () => {
    location.href = `${own}leaves.svg?${address}`;
  },
  policy: () => {
    location.href = `${own}none.svg`;
  },
};

try {
  ways[way]();
} catch (problem) {
  parent.postMessage(`${way}: ${problem}`, "*");
}

parent.postMessage(way, "*");
