/**
 * Pressing the middle button over a scrollable element starts the webview autoscroll, which
 * swallows the click, so `auxclick` never fires. Needed by widgets with middle click actions.
 */
export function disableMiddleClickAutoscroll(target: EventTarget = globalThis): void {
  target.addEventListener("mousedown", (e) => {
    if ((e as MouseEvent).button === 1) e.preventDefault();
  });
}
