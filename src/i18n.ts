import { en } from "./locales/en";
import { ru, type Dict } from "./locales/ru";
import type { AppMessage } from "./types";

export type Lang = "ru" | "en";
export type { Dict };

const LOCALES: Record<Lang, Dict> = { ru, en };

export function getDict(lang: Lang): Dict {
  return LOCALES[lang] ?? ru;
}

export function fmt(template: string, vars: Record<string, string | number>): string {
  return template.replace(/\{(\w+)\}/g, (_, key) => String(vars[key] ?? ""));
}

function isAppMessage(value: unknown): value is AppMessage {
  return (
    typeof value === "object" &&
    value !== null &&
    typeof (value as AppMessage).code === "string"
  );
}

function lookup(t: Dict, code: string): string | undefined {
  const dict = t as Record<string, string | undefined>;
  return Object.prototype.hasOwnProperty.call(dict, code) ? dict[code] : undefined;
}

export function translateMessage(
  t: Dict,
  msg: AppMessage | string | null | undefined
): string {
  if (msg === null || msg === undefined) return "";
  if (typeof msg === "string") return msg;
  if (!isAppMessage(msg)) return String(msg);

  const template = lookup(t, msg.code);
  if (template === undefined) return msg.code;

  const vars: Record<string, string | number> = {};
  if (msg.params) {
    for (const [key, value] of Object.entries(msg.params)) {
      if (typeof value === "string" || typeof value === "number") {
        vars[key] = value;
      } else if (isAppMessage(value)) {
        vars[key] = translateMessage(t, value);
      } else {
        vars[key] = value === null || value === undefined ? "" : String(value);
      }
    }
  }
  return fmt(template, vars);
}

export function translateError(t: Dict, error: unknown): string {
  if (isAppMessage(error)) return translateMessage(t, error);
  if (typeof error === "string") {
    try {
      const parsed: unknown = JSON.parse(error);
      if (isAppMessage(parsed)) return translateMessage(t, parsed);
    } catch {

    }
    return error;
  }
  return String(error ?? "");
}
