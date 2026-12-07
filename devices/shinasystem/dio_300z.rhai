// ShinaSystem DIO-300Z — SiHAS DI/DO Module
// Port of the zigbee-herdsman-converters definition (src/devices/shinasystem.ts, "DIO-300Z").

import "local";

device(#{
    zigbee_model: ["DIO-300Z"],
    model: "DIO-300Z",
    vendor: "ShinaSystem",
    description: "SiHAS DI/DO Module",
    ota: true,

    exposes: [
        e::action(["single", "double", "long"]),
    ],

    from_zigbee: [local::fz_sihas_action()],

    extend: [
        enum_lookup(#{ name: "di_status", lookup: [["Close", 0], ["Open", 1]], cluster: "genOnOff", attribute: #{ id: 36873, type: 32 }, description: "Indicates whether the DI(Digital Input) is open or closed", reporting: #{ min: 0, max: "1_HOUR", change: 1 }, access: "STATE_GET" }),
        on_off(#{ power_on_behavior: false }),
        enum_lookup(#{ name: "di_type", lookup: [["Button", 0], ["Door", 1]], cluster: "genOnOff", attribute: #{ id: 36874, type: 32 }, description: "Set the DI(Digital Input) type to either a button or door sensor(latch) type", reporting: #{ min: 0, max: "1_HOUR", change: 1 } }),
        enum_lookup(#{ name: "do_type", lookup: [["Pulse", 0], ["Latch", 1]], cluster: "genOnOff", attribute: #{ id: 36875, type: 32 }, description: "Set the DO(Digital Output) type to either a pulse or latch type", reporting: #{ min: 0, max: "1_HOUR", change: 1 } }),
        enum_lookup(#{ name: "di_do_link", lookup: [["Off", 0], ["On", 1]], cluster: "genOnOff", attribute: #{ id: 36876, type: 32 }, description: "Configure DO linkage according to DI status. When set to ON, DO is output according to the DI input.", reporting: #{ min: 0, max: "1_HOUR", change: 1 } }),
        numeric(#{ name: "do_pulse_time", cluster: "genOnOff", attribute: #{ id: 36877, type: 33 }, description: "When the DO output is set to pulse type, you can set the DO pulse time. The unit is milliseconds.", value_min: 100, value_max: 3000, value_step: 100, unit: "ms", reporting: #{ min: 0, max: "1_HOUR", change: 1 } }),
    ],
});
