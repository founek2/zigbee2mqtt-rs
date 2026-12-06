// Legrand 412171 — DIN contactor module
// Port of the zigbee-herdsman-converters definition (src/devices/legrand.ts, "412171").

device(#{
    zigbee_model: [" Contactor\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000\u0000"],
    model: "412171",
    vendor: "Legrand",
    description: "DIN contactor module",
    white_label: [
        #{ vendor: "BTicino", model: "FC80CC" },
    ],
    ota: true,

    exposes: [
        e::enum_("device_mode", access::ALL, ["switch", "auto"]).with_description("Switch: allow manual on/off, auto uses contact's C1/C2 wired actions for Peak/Off-Peak electricity rates"),
        e::enum_("auto_mode", access::STATE_SET, ["off", "auto", "on_override"]).with_description("Off/auto/on (override) (works only if device is set to \"auto\" mode)"),
    ],

    from_zigbee: [fz::identify(), legrand::fz_cluster_fc01(), fz::electrical_measurement()],
    to_zigbee: [legrand::tz_legrand_device_mode(), legrand::tz_identify(), legrand::tz_auto_mode(), tz::electrical_measurement_power()],

    extend: [
        legrand::devices_cluster(),
        legrand::devices3_cluster(),
        on_off(),
        electricity_meter(#{ cluster: "electrical", voltage: false, current: false }),
    ],
});
