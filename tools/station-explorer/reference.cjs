// Bundle the US 2027 page's own renderers without running its catalog loader.
// Keep the research site's deployed files and global scope independent.
const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
module.exports = function reference(pages, stage) {
  const read = (name) => fs.readFileSync(path.join(pages, name), "utf8");
  const app = read("app.js");
  const names = [
    "heading",
    "months",
    "fmt",
    "icon",
    "forward",
    "wrapTable",
    "trendSegment",
    "monthlyPlot",
    "normalLabels",
    "normalUnits",
    "seasonalTabs",
    "seasonalColors",
    "seasonalPlot",
    "setupTabs",
  ];
  // Top-level declarations in the reference bundle are flush left. Stop at
  // the next declaration and fail the build if a shared definition moves.
  const parts = app.split(/(?=^(?:const |let |(?:async )?function ))/m);
  const source = names
    .map((name) => {
      const found = parts.filter((s) =>
        new RegExp("^(?:const |function )" + name + "\\b").test(s),
      );
      assert.equal(found.length, 1, "US 2027 component " + name);
      return found[0];
    })
    .join("\n");
  const js =
    '"use strict";\nconst us2027 = (() => {\n' +
    source +
    "\nreturn {" +
    names.join(",") +
    "};\n})();\n";
  new (require("node:vm").Script)(js);
  fs.writeFileSync(path.join(stage, "us2027.js"), js);
  // Scope the original stylesheet to the shared components, leaving the
  // relief map, network filters and evidence matrix untouched.
  fs.writeFileSync(
    path.join(stage, "us2027.css"),
    "@scope (header, #filters, .panels, #picker, .station-overview, .station-plot) to (.map) {\n" +
      read("atlas.css") +
      "\n}\n",
  );
};
