// Tuya TS011F_2_gang_2_usb_wall — 2 gang 2 usb wall outlet
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS011F_2_gang_2_usb_wall").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_3zofvcaa" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_pvlvoxvt" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_lqb7lcq9" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3210_lqb7lcq9" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3210_urjf5u18" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3210_8n4dn1ne" },
    ],
    model: "TS011F_2_gang_2_usb_wall",
    vendor: "Tuya",
    description: "2 gang 2 usb wall outlet",
    white_label: [
        #{ vendor: "Nova Digital", model: "NTS2-W-B", description: "2 gang 2 usb wall outlet 4x2", fingerprint: [#{ manufacturer_name: "_TZ3000_lqb7lcq9" }] },
        #{ vendor: "Nova Digital", model: "SA-WK", description: "Safira Full Switch 1 gang + socket 20A + USB-A + USB-C 4x2", fingerprint: [#{ manufacturer_name: "_TZ3210_lqb7lcq9" }] },
        #{ vendor: "AVATTO", model: "ZWOT12", description: "2 gang 2 usb wall outlet 4x2", fingerprint: [#{ manufacturer_name: "_TZ3210_urjf5u18" }] },
        #{ vendor: "Coibeu", model: "ZB414", description: "2 gang 2 usb wall outlet 4x2", fingerprint: [#{ manufacturer_name: "_TZ3210_8n4dn1ne" }] },
    ],
    endpoints: #{ l1: 1, l2: 2, l3: 3, l4: 4 },
    multi_endpoint: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ backlight_mode_low_medium_high: true, endpoints: ["l1", "l2", "l3", "l4"], child_lock: true }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 3 }),
        zcl::bind("genOnOff", #{ endpoint: 4 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 4 }),
    ],
});
