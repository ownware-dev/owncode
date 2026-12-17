import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { Sample } from "../../app/Sample";
import fixture from "../../app/sample.json";
import { getMessages } from "../i18n";

describe("Disposable offline sample", () => {
  it.each(["en", "pt-BR"] as const)(
    "labels the recording and renders the original in %s",
    (locale) => {
      const t = getMessages(locale).sample;
      const html = renderToStaticMarkup(<Sample t={t} close={() => undefined} />);
      expect(html).toContain(t.offline);
      expect(html).toContain(t.privacy);
      expect(html).toContain(t.original);
      expect(html).toContain('aria-expanded="true"');
      expect(html).toContain(fixture.before.replace(">", "&gt;"));
      expect(html).toContain(fixture.after.replace(">", "&gt;"));
      expect(html).not.toContain("<form");
    },
  );
});
