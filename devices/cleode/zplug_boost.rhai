// CLEODE ZPLUG_Boost — ZPlug boost
// Port of the zigbee-herdsman-converters definition (src/devices/cleode.ts, "ZPLUG_Boost").

device(#{
    zigbee_model: ["ZPLUG"],
    model: "ZPLUG_Boost",
    vendor: "CLEODE",
    description: "ZPlug boost",

    extend: [
        on_off(),
        electricity_meter(#{ cluster: "metering" }),
    ],
});
