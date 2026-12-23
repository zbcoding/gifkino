// ☰ ▸ About (desktop `dialogs.rs` `about_dialog`): Details, Feedback,
// Licenses. The licences name, and link to the source of, what the page carries besides Gifkino's own
// code: Gifsicle, Mediabunny, and ffmpeg.wasm (downloaded when a video needs it).

import cargoToml from "../../../../Cargo.toml?raw";
import gifsicleBuild from "../gifsicle/build.sh?raw";
import iconUrl from "../../../public/images/icon.svg";
import type { App } from "../app";
import { t } from "../i18n";
import { alertDialog } from "../ui/dialog";
import { h } from "../ui/dom";
import { actionRow, group } from "../ui/prefs";

const REPOSITORY_URL = "https://github.com/zbcoding/gifkino";
const ISSUES_URL = "https://github.com/zbcoding/gifkino/issues";
const FEEDBACK_FORM_URL = "https://tally.so/r/A7kKVz";
export const TERMS_URL = "/terms/";
/** The desktop app's version, so a release bumps `Cargo.toml` and nothing here. */
const VERSION = /^version = "([^"]+)"/m.exec(cargoToml)?.[1] ?? "";
/** The version `gifsicle.wasm` was built from. */
const GIFSICLE_VERSION = /^gifsicle=(.+)$/m.exec(gifsicleBuild)?.[1] ?? "";
/** The ffmpeg.wasm tag whose `packages/core` is `__FFMPEG_CORE_VERSION__`; the two are numbered apart. */
const FFMPEG_CORE_TAG = "v12.15";

export function install(app: App): void {
  app.registerCommand({ id: "about", label: "About", menu: "app", run: showAbout });
}

/** Desktop `fact_row`: a fact as the row's prominent line under a dim title. */
function factRow(title: string, value: string): HTMLElement {
  const row = actionRow(title, null, value);
  row.classList.add("property");
  return row;
}

/** Desktop `link_row`: the whole row opens `url`. */
function linkRow(title: string, subtitle: string, url: string): HTMLElement {
  const row = actionRow(title, h("span", { class: "dim", "aria-hidden": "true" }, "↗"), subtitle);
  return h(
    "a",
    { class: "pref-row link-row", href: url, target: "_blank", rel: "noopener noreferrer" },
    ...row.childNodes,
  );
}

function showAbout(): void {
  const licenses = group(
    t("Licenses"),
    factRow("Gifkino", "MIT"),
    linkRow(
      `FFmpeg (ffmpeg.wasm core ${__FFMPEG_CORE_VERSION__})`,
      "GPL-2.0-or-later · © 2000–2023 the FFmpeg developers",
      `https://github.com/ffmpegwasm/ffmpeg.wasm/tree/${FFMPEG_CORE_TAG}`,
    ),
    linkRow(
      `Gifsicle ${GIFSICLE_VERSION}`,
      "GPL-2.0 · © 1997–2025 Eddie Kohler",
      `https://www.lcdf.org/gifsicle/gifsicle-${GIFSICLE_VERSION}.tar.gz`,
    ),
    linkRow(
      // Translators: About dialog row that opens the script the bundled Gifsicle was compiled with.
      t("Gifsicle build script"),
      "web/editor/src/gifsicle/build.sh",
      `${REPOSITORY_URL}/blob/main/web/editor/src/gifsicle/build.sh`,
    ),
    linkRow(
      `Mediabunny ${__MEDIABUNNY_VERSION__}`,
      "MPL-2.0 · © 2026 Vanilagy and contributors",
      `https://github.com/Vanilagy/mediabunny/tree/v${__MEDIABUNNY_VERSION__}`,
    ),
    linkRow("GNU General Public License", "GPL-2.0", "/licenses/gpl-2.0.txt"),
  );
  licenses.append(
    h(
      "p",
      { class: "pref-description" },
      // Translators: Under the About dialog's list of licences. The names are the components' own.
      t("FFmpeg, Gifsicle and Mediabunny link to their source code."),
      h("br"),
      "© 2026 zbcoding",
    ),
  );
  const content = h(
    "div",
    { class: "about" },
    h(
      "div",
      { class: "about-banner" },
      h("img", { src: iconUrl, alt: "", width: "96", height: "96" }),
      h("h1", {}, "Gifkino"),
      h("span", { class: "dim" }, "zbcoding"),
    ),
    group(
      t("Details"),
      factRow(t("Version"), VERSION),
      linkRow(t("Repository"), "github.com/zbcoding/gifkino", REPOSITORY_URL),
      linkRow(
        // Translators: About dialog row that opens the website's combined about, terms of use and privacy page.
        t("Terms and privacy"),
        // Translators: Subtitle of the row that opens the website's terms and privacy page.
        t("Nothing you open leaves your device. For ages 13 and up."),
        TERMS_URL,
      ),
    ),
    group(
      t("Feedback"),
      linkRow(
        t("Report an issue on GitHub"),
        // Translators: Why this is the first of the two feedback rows.
        t("Tracked and answered. Needs a GitHub account."),
        ISSUES_URL,
      ),
      linkRow(
        t("Quick feedback form"),
        // Translators: The second feedback row, for a user with no account.
        t("About a minute, no account needed."),
        FEEDBACK_FORM_URL,
      ),
    ),
    licenses,
  );
  void alertDialog({
    title: t("About"),
    content,
    // Translators: Dismisses a dialog that only explains something.
    responses: [{ id: "close", label: t("Close") }],
    close: "close",
  }).answer;
}
