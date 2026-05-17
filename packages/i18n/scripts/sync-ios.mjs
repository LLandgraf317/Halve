#!/usr/bin/env node
// Builds apps/ios/Halve/Resources/Localizable.xcstrings from the JSON locales.
// String Catalog format reference:
// https://developer.apple.com/documentation/xcode/localizing-and-varying-text-with-a-string-catalog

import { readFile, writeFile, mkdir } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "..");
const repoRoot = resolve(root, "..", "..");
const locales = ["en", "ko", "de", "es"];
const sourceLocale = "en";

const flatten = (obj, prefix = "", out = {}) => {
    for (const [k, v] of Object.entries(obj)) {
        const key = prefix ? `${prefix}.${k}` : k;
        if (v && typeof v === "object" && !Array.isArray(v)) flatten(v, key, out);
        else out[key] = String(v);
    }
    return out;
};

// Apple uses %1$@, %2$@ for positional args. Our JSON uses {name} placeholders.
// Convert {placeholder} to %@ (Apple's automatic positional arg form).
const convertPlaceholders = (s) => s.replace(/\{[^}]+\}/g, "%@");

const flat = {};
for (const loc of locales) {
    const raw = JSON.parse(await readFile(resolve(root, "locales", `${loc}.json`), "utf8"));
    flat[loc] = flatten(raw);
}

const strings = {};
for (const key of Object.keys(flat[sourceLocale])) {
    const localizations = {};
    for (const loc of locales) {
        const value = flat[loc][key] ?? flat[sourceLocale][key];
        localizations[loc] = {
            stringUnit: { state: "translated", value: convertPlaceholders(value) },
        };
    }
    strings[key] = { extractionState: "manual", localizations };
}

const catalog = { sourceLanguage: sourceLocale, strings, version: "1.0" };

const outPath = resolve(repoRoot, "apps", "ios", "Halve", "Resources", "Localizable.xcstrings");
await mkdir(dirname(outPath), { recursive: true });
await writeFile(outPath, JSON.stringify(catalog, null, 2) + "\n");
console.log(`Wrote ${outPath} (${Object.keys(strings).length} keys × ${locales.length} locales)`);
