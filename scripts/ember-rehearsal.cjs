// Only run from the Rust test in an isolated network namespace.
// The port is allocated by the in-memory simulator; no target host is accepted.
const fs = require("node:fs");
const assert = require("node:assert/strict");
const path = require("node:path");
const [dir, port, phase] = process.argv.slice(2);
assert.equal(path.dirname(dir), process.env.TMPDIR);
assert.match(path.basename(dir), /^z2m-rs-sim-\d+-\d+-herdsman$/);
assert.match(port, /^[0-9]{1,5}$/);
assert(["seed", "return"].includes(phase));
assert.equal(process.platform, "linux");
assert.deepEqual(
  fs
    .readFileSync("/proc/net/dev", "utf8")
    .trim()
    .split("\n")
    .slice(2)
    .map((line) => line.split(":")[0].trim()),
  ["lo"],
  "needs an isolated netns",
);
if (phase === "seed") assert.deepEqual(fs.readdirSync(dir), []);
assert.equal(require("zigbee-herdsman/package.json").version, "10.0.4");
const { Controller } = require("zigbee-herdsman");
const c = new Controller({
  network: {
    panID: 0x1a62,
    extendedPanID: [1, 2, 3, 4, 5, 6, 7, 8],
    channelList: [15],
    networkKey: Array(16).fill(7),
  },
  serialPort: {
    adapter: "ember",
    path: "tcp://127.0.0.1:" + port,
    baudRate: 115200,
    rtscts: false,
  },
  databasePath: path.join(dir, "database.db"),
  databaseBackupPath: path.join(dir, "database.db.bak"),
  backupPath: path.join(dir, "coordinator_backup.json"),
  adapter: {},
});
async function main() {
  const status = await c.start();
  const plug = () =>
    c.getDevices().find((x) => x.ieeeAddr === "0x00124b0000000001");
  if (phase === "seed") {
    assert.equal(status, "reset");
    await c.permitJoin(30);
    for (let i = 0; i < 100 && plug()?.interviewState !== "SUCCESSFUL"; i++)
      await new Promise((r) => setTimeout(r, 100));
    await c.permitJoin(0);
  } else {
    assert.equal(status, "resumed");
  }
  assert.equal(plug()?.interviewState, "SUCCESSFUL");
  const ep = plug().getEndpoint(1);
  const isOn = async () =>
    Boolean((await ep.read("genOnOff", ["onOff"])).onOff);
  assert.equal(await isOn(), phase === "return");
  if (phase === "return") {
    await ep.command("genOnOff", "off", {});
    assert.equal(await isOn(), false);
  }
  await c.stop();
}
main().then(
  () => process.exit(0),
  (e) => {
    console.error(e.message);
    process.exit(1);
  },
);
