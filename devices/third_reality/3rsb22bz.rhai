// Third Reality 3RSB22BZ — Smart button
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RSB22BZ").

device(#{
    zigbee_model: ["3RSB22BZ"],
    model: "3RSB22BZ",
    vendor: "Third Reality",
    description: "Smart button",
    ota: true,

    exposes: [
        e::action(["single", "double", "hold", "release"]),
    ],

    from_zigbee: [#{ cluster: "genMultistateInput", types: ["readResponse", "attributeReport"],
           // no presentValue is no press; values outside the lookup are `many`
           convert: |msg, meta| {
               let clicks = msg.data.presentValue;
               if clicks == () { return (); }
               let action = switch clicks { 0 => "hold", 1 => "single", 2 => "double", 3 => "triple", 4 => "quadruple", 255 => "release", _ => "many" };
               #{ action: action }
           } }],

    extend: [
        battery(),
        force_power_source("Battery"),
        custom_cluster("3rButtonSpecialCluster", 65281, #{ "cancelDoubleClick": #{ id: 0, type: 32 } }, #{ manufacturer_code: 4659 }),
    ],
});
