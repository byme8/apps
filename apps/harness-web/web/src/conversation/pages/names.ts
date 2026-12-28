const SCHEME = /^[a-z][a-z0-9+.-]*:/i;
const OF_FILE = /^file:(\/\/(localhost)?)?(?=\/[^/])/i;
const PAGE = /[^/]\.html$/i;
const LOCAL_SITE = /^http:\/\/(localhost|127\.0\.0\.1|\[::1\])(:\d{1,5})?([/?#]\S*)?$/i;

function decoded(text: string): string {
  try {
    return decodeURIComponent(text);
  } catch {
    return text;
  }
}

function isHidden(part: string): boolean {
  return part.startsWith(".") && part !== "." && part !== "..";
}

export function pageNamed(text: string): string | null {
  const isFile = OF_FILE.test(text);
  const path = isFile ? decoded(text.replace(OF_FILE, "")) : text;
  const isElsewhere = SCHEME.test(path) || path.startsWith("//");
  const isPlain = path === path.trim() && !/[\n\r]/.test(path);

  if (isElsewhere || !isPlain || !PAGE.test(path) || path.split("/").some(isHidden)) {
    return null;
  }

  return path;
}

export function pageLinked(address: string): string | null {
  const [path = ""] = address.split(/[?#]/);

  return SCHEME.test(path) ? pageNamed(path) : pageNamed(decoded(path));
}

export function isLocalSite(text: string): boolean {
  return LOCAL_SITE.test(text);
}
