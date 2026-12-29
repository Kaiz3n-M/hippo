#!/usr/bin/env node
'use strict';
// Runs the released hippo-mem binary. Nothing here may write to stdout: with
// `serve` it carries the MCP protocol.
require('../lib/main').main(process.argv.slice(2)).catch((error) => {
  process.stderr.write(`hippo-mem: ${error.message}\n`);
  process.exitCode = 1;
});
