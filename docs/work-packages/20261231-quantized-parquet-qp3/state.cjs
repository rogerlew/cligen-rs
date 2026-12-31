// Capture publication, objects, receipts and directory membership without atime.
const fs = require("node:fs");
const {join} = require("node:path");
const root = process.argv[2];
function visit(path) {
  const item = fs.lstatSync(join(root,path), {bigint:true});
  if (item.isSymbolicLink()) throw Error(path);
  console.log([path,item.ino,item.size,item.mtimeNs,item.mode,item.nlink].join(","));
  if (item.isDirectory()) for (const f of fs.readdirSync(join(root,path)).sort()) visit(join(path,f));
}
visit(".");
