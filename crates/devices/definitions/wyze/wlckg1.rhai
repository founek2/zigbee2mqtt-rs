// Wyze WLCKG1 — Lock
// Port of the zigbee-herdsman-converters definition (src/devices/wyze.ts, "WLCKG1").

device(#{
    zigbee_model: ["Ford"],
    model: "WLCKG1",
    vendor: "Wyze",
    description: "Lock",

    exposes: [
        e::lock(),
        e::battery(),
    ],

    from_zigbee: [
        fz::battery(),
        // fzLocal.wyzeLockRaw. The lock state is in byte 80 of the 85 byte frames of cluster
        // 0xFC00 (the 123 byte heartbeats always have 0 there); fz.lock is left out on purpose,
        // as the hourly lockState report always says locked. Frames can arrive out of order:
        // byte 3 is a sequence number, and an older frame is skipped.
        #{ cluster: "64512", types: ["raw"], convert: |msg, meta| {
            let raw = msg.data.raw;
            if raw.len() > 3 {
                let seq = raw[3];
                let key = `wyze_lock_raw_seq_${msg.endpoint}`;
                let last = store_get(meta, key);
                if last != () && seq <= last && last - seq < 50 { return (); }
                store_put(meta, key, seq);
            }
            if raw.len() != 85 { return (); }
            let state = raw[80] & 3;
            if state == 3 { return #{ state: "LOCK", lock_state: "locked" }; }
            if state == 0 { return #{ state: "UNLOCK", lock_state: "unlocked" }; }
        } },
    ],
    to_zigbee: [tz::lock()],

    configure: [
        zcl::bind("closuresDoorLock"),
        zcl::bind("genPowerCfg"),
        reporting::battery_percentage_remaining(),
    ],
});
