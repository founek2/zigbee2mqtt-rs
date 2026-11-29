// SONOFF ZBMINI-L — Zigbee smart switch (no neutral)
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).
// herdsman's configure unbinds genPollCtrl when zigbee2mqtt bound it before (the device then
// polls slower, Koenkk/zigbee2mqtt#11676); nothing here binds genPollCtrl, so only the power
// source is set.

device(#{
    zigbee_model: ["ZBMINI-L"],
    model: "ZBMINI-L",
    vendor: "SONOFF",
    description: "Zigbee smart switch (no neutral)",
    ota: true,
    extend: [on_off()],
    configure: [zcl::set_power_source("Mains (single phase)")],
});
