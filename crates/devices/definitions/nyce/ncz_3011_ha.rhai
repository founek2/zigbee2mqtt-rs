// Nyce NCZ-3011-HA — Door/window sensor
// Port of the zigbee-herdsman-converters definition (src/devices/nyce.ts, "NCZ-3011-HA").
// The NCZ-3011-HA fails the IAS CIE address write during the interview
// (https://github.com/Koenkk/zigbee2mqtt/issues/32480); configure finishes the enrollment
// (`ensureNyceIasEnrollment`). Its error names the state read, without the error of the
// enrollment attempt that herdsman adds to it.

fn read_ias_state() {
    zcl::read("ssIasZone", ["zoneState", "iasCieAddr", "zoneStatus"], #{ endpoint: 1, send_policy: "immediate" })
}

fn has_expected_state(state, coordinator) {
    state.zoneState == 1 && type_of(state.iasCieAddr) == "string" && state.iasCieAddr.to_lower() == coordinator.to_lower()
}

// JSON.stringify of the read: the attributes in the order they were asked for
fn state_text(state) {
    let parts = [];
    for name in ["zoneState", "iasCieAddr", "zoneStatus"] {
        if name in state { parts.push(`"${name}":${json_stringify(state[name])}`); }
    }
    `{${parts.join(",")}}`
}

// ensureNyceIasEnrollment(endpoint, coordinatorEndpoint)
fn ensure_ias_enrollment() {
    zcl::computed(|meta| {
        let coordinator = meta.coordinator;
        [zcl::read_then(read_ias_state(), |state, meta| {
            if has_expected_state(state, coordinator) { return []; }
            [
                zcl::attempt([
                    zcl::write("ssIasZone", [["iasCieAddr", coordinator]], #{ endpoint: 1, send_policy: "immediate" }),
                    zcl::command("ssIasZone", "enrollRsp", #{ enrollrspcode: 0, zoneid: 23 }, #{ endpoint: 1, disable_default_response: true, send_policy: "immediate" }),
                ]),
                zcl::wait(500),
                zcl::read_then(read_ias_state(), |state, meta| {
                    if has_expected_state(state, coordinator) { return []; }
                    [zcl::fail(`NYCE IAS enrollment failed; expected zoneState=1 and iasCieAddr=${coordinator}, got ${state_text(state)}`)]
                }),
            ]
        })]
    })
}

device(#{
    zigbee_model: ["3011"],
    model: "NCZ-3011-HA",
    vendor: "Nyce",
    description: "Door/window sensor",

    exposes: [
        e::contact(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::ias_contact_alarm_1_report(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        ensure_ias_enrollment(),
    ],
});
