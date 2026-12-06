// Third Reality 3RSS008Z — RealitySwitch Plus
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RSS008Z").

device(#{
    zigbee_model: ["3RSS008Z"],
    model: "3RSS008Z",
    vendor: "Third Reality",
    description: "RealitySwitch Plus",

    exposes: [
        e::switch_(),
        e::battery(),
        e::battery_voltage(),
    ],

    from_zigbee: [fz::on_off(), fz::battery(#{ voltage_to_percentage: "3V_2100" })],
    to_zigbee: [tz::on_off(), tz::ignore("transition")],
});
