'use strict';
// Paths of this repository.
const path = require('node:path');

// scripts/js/lib of the migrate-converter skill (.claude/skills/migrate-converter)
const root = path.resolve(__dirname, '../../../../../..');

module.exports = {
  root,
  devices: path.join(root, 'devices'),
  herdsmanClusters: path.join(
    root,
    'crates/protocol/src/zcl/herdsman_clusters.json',
  ),
};
