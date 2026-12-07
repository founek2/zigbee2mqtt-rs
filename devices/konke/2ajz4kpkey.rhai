// Konke 2AJZ4KPKEY — Multi-function button
// Port of the zigbee-herdsman-converters definition (src/devices/konke.ts, "2AJZ4KPKEY").

device(#{
    zigbee_model: ["3AFE170100510001", "3AFE280100510001"],
    model: "2AJZ4KPKEY",
    vendor: "Konke",
    description: "Multi-function button",

    exposes: [
        e::battery_low(),
        e::battery(),
        e::action(["single", "double", "hold"]),
    ],

    from_zigbee: [#{ cluster: "genOnOff", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let action = switch msg.data.onOff { 128 => "single", 129 => "double", 130 => "hold" };
               if action == () { () } else { #{ action: action } }
           } }, fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } })],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::set_power_source("Battery"),
    ],
});
