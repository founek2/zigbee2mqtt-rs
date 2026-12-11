// Profalux MAI-ZTP20F — Cover remote
// Port of the zigbee-herdsman-converters definition (src/devices/profalux.ts, "MAI-ZTP20F").

device(#{
    zigbee_model: ["MAI-ZTP20F"],
    model: "MAI-ZTP20F",
    vendor: "Profalux",
    description: "Cover remote",

    exposes: [
        e::action(["up", "down", "stop"]),
    ],

    from_zigbee: [#{ cluster: "genLevelCtrl", types: ["commandMove", "commandMoveWithOnOff"], convert: |msg, meta| { if already_processed(msg, meta) { return (); } #{ action: if msg.data.movemode == 1 { "down" } else { "up" } } } }, #{ cluster: "genLevelCtrl", types: ["commandStop", "commandStopWithOnOff"], convert: |msg, meta| { if already_processed(msg, meta) { return (); } #{ action: "stop" } } }],

    extend: [
        battery(#{ voltage: true, voltage_to_percentage: #{ min: 2200, max: 3100 }, percentage_reporting: false }),
        force_power_source("Battery"),
    ],
    poll: [#{ interval: 86400, actions: [zcl::optional(zcl::read("genPowerCfg", ["batteryVoltage"], #{ send_policy: "queue" }))] }],
});
