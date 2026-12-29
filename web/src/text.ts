// Writing the same text again makes screen readers repeat it and drops their place.
export function setText(el: Element, text: string): void {
  if (el.textContent !== text) el.textContent = text;
}
