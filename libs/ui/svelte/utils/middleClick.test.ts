import assert from "node:assert/strict";
import { test } from "node:test";

import { disableMiddleClickAutoscroll } from "./middleClick.ts";

function pressIsPrevented(button: number): boolean {
  const target = new EventTarget();
  disableMiddleClickAutoscroll(target);
  const event = Object.assign(new Event("mousedown", { cancelable: true }), { button });
  target.dispatchEvent(event);
  return event.defaultPrevented;
}

test("the middle button does not start the webview autoscroll", () => {
  assert.equal(pressIsPrevented(1), true);
});

test("other buttons keep their default behavior", () => {
  assert.equal(pressIsPrevented(0), false);
  assert.equal(pressIsPrevented(2), false);
});
