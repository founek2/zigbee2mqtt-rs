// Tuya TS011F_socket_module — Socket module
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS011F_socket_module").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_oiymh3qu" },
    ],
    model: "TS011F_socket_module",
    vendor: "Tuya",
    description: "Socket module",
    white_label: [
        #{ vendor: "LoraTap", model: "RR400ZB" },
        #{ vendor: "LoraTap", model: "SP400ZB" },
    ],

    extend: [
        tuya::base(),
        tuya::on_off(#{}),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
    ],
});
