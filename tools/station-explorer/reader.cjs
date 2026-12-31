// Use the US 2027 notebook shell and stylesheet. Only the navigation,
// release and page content belong to the combined station collection.
const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
module.exports = function reader(reference, stage, relief) {
  const source = fs.readFileSync(path.join(reference, "index.html"), "utf8");
  const original = source.match(/<header>[^]*?<\/header>/)?.[0];
  assert(
    original?.includes('class="wrap top"') &&
      original.includes('class="edition"'),
  );
  const pages = [
    ["index.html", "Stations"],
    ["guide.htm", "Guide"],
    ["methods.html", "Methods"],
    ["benchmarks.html", "Benchmarks"],
    ["about.html", "About"],
  ];
  function header(active) {
    const links = pages
      .map(
        ([file, title]) =>
          `<a href="${file}"${file === active ? ' aria-current="page"' : ""}>${title}</a>`,
      )
      .join("");
    return original
      .replace('href="./"', 'href="index.html"')
      .replace(/<nav [^]*?<\/nav>/, `<nav aria-label="Primary">${links}</nav>`)
      .replace(
        /<span class="edition">.*?<\/span>/,
        '<span class="edition">US climate <b>Research</b></span>',
      );
  }
  fs.copyFileSync(
    path.join(reference, "atlas.css"),
    path.join(stage, "atlas.css"),
  );
  for (const [file, title] of pages.slice(1)) {
    const body = fs
      .readFileSync(path.join(__dirname, file), "utf8")
      .replace(
        "@RELIEF@",
        relief
          ? "The shaded relief in the contiguous US comes from the 2024 USGS 3D Elevation Program."
          : "",
      );
    const html = `<!doctype html>
<html lang="en"><head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>${title} · US climate stations · CLIGEN</title>
<link rel="stylesheet" href="atlas.css" />
${
  file === "benchmarks.html"
    ? `<style>
@media (max-width: 680px) {
  .benchmarks :is(th, td) { white-space: normal; padding: 8px 3px }
  .benchmarks thead th:not(:first-child), #native td:last-child { white-space: nowrap }
  #sensors thead th { white-space: normal }
  .benchmarks .study-links a { margin: 0; padding: 6px }
}
</style>`
    : ""
}
<link rel="icon" href="data:," />
</head><body>
<a class="skip" href="#main">Skip to content</a>
${header(file)}
${body}
<footer class="wrap"><span>CLIGEN &nbsp; / &nbsp; Retrospective research</span><span>GHCN v4 &nbsp; · &nbsp; SNOTEL v3</span></footer>
</body></html>`;
    fs.writeFileSync(path.join(stage, file), html);
  }
  return header("index.html");
};
