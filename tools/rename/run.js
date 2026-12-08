#!/usr/bin/env node
'use strict';
// Runs the rename command alone: node tools/rename/run.js <verb> [options].
// The full CLI loads every command, and between the content run and the moves run of one chunk the other commands cannot
// find their files. This launcher loads only the rename command, so a chunk can run both phases from the same tree.

process.exit(require('../commands/rename').run(process.argv.slice(2)));
