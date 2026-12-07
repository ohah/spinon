const firstElementNamed = (parent, name) => {
  if (parent === null) return null;
  for (let child = parent.firstChild; child !== null; child = child.nextSibling) {
    if (child.nodeType === 1 && child.localName === name) return child;
  }
  return null;
};

const root = document.documentElement;
const body = document.body;
const app = firstElementNamed(body, "main");
const grid = firstElementNamed(app, "div");
let directGridItems = 0;
if (grid !== null) {
  for (let child = grid.firstChild; child !== null; child = child.nextSibling) {
    if (child.nodeType === 1) directGridItems += 1;
  }
}
if (!root || root.localName !== "html" || !body || !app || app.id !== "app" ||
    !grid || grid.id !== "grid" || directGridItems !== 6) {
  throw new Error("zero-cap overflow mobile smoke 문서 구조가 다릅니다");
}
app.setAttribute("data-runtime", "ready");
