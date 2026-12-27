// ADEO SIN-4-FP-21_EQU — Equation pilot wire heating module
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "SIN-4-FP-21_EQU").

device(#{
    zigbee_model: ["SIN-4-FP-21_EQU"],
    model: "SIN-4-FP-21_EQU",
    vendor: "ADEO",
    description: "Equation pilot wire heating module",
    ota: true,

    exposes: [
        e::switch_(),
        e::power(),
        e::energy(),
    ],

    from_zigbee: [fz::on_off(), fz::metering()],
    to_zigbee: [tz::on_off()],

    extend: [
        custom_cluster("customClusterNodOnPilotWire", 64512, #{ "mode": #{ id: 0, type: 32, write: true, max: 255 } }, #{ manufacturer_code: 4747, commands: #{ "setMode": #{ id: 0, parameters: [#{ "name": "mode", "type": 32, "max": 255 }] } } }),
        nodon::pilot_wire(true),
    ],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("genIdentify", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1, min: 1, max: 3600, change: 0 }),
        reporting::read_metering_multiplier_divisor(#{ endpoint: 1 }),
        reporting::instantaneous_demand(#{ endpoint: 1 }),
        reporting::current_summ_delivered(#{ endpoint: 1 }),
    ],
});
