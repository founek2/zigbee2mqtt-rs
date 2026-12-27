// CTM Lyng mTouch_Astro — mTouch Astro OP, astro clock
// Port of the zigbee-herdsman-converters definition (src/devices/ctm.ts, "mTouch_Astro").

import "local";

device(#{
    zigbee_model: ["mTouch Astro"],
    model: "mTouch_Astro",
    vendor: "CTM Lyng",
    description: "mTouch Astro OP, astro clock",
    disable_default_response: true,

    exposes: [
        e::switch_(),
        e::action(["on", "off"]),
        e::enum_("device_mode", access::STATE, ["astro_clock", "timer", "daily_timer", "weekly_timer"]).with_description("Device mode."),
        e::binary("device_enabled", access::ALL, "ON", "OFF").with_description("Turn the device on or off"),
        e::binary("child_lock", access::STATE, "locked", "unlocked").with_description("Physical input on the device enabled/disabled"),
        e::numeric("group_id", access::STATE).with_description("The device sends commands with this group ID. Put devices in this group to control them."),
    ],

    from_zigbee: [
        fz::on_off(),
        fz::command_on(),
        fz::command_off(),
        // fzLocal.ctm_device_mode
        #{ cluster: "genOnOff", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| if msg.data.deviceMode != () {
               #{ device_mode: get_from_lookup(msg.data.deviceMode, #{ "0": "astro_clock", "1": "timer", "2": "daily_timer", "3": "weekly_timer" }) }
           } },
        local::fz_device_enabled("deviceEnabled"),
        // fzLocal.ctm_child_lock
        #{ cluster: "genOnOff", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| if msg.data.childLock != () { #{ child_lock: if js_truthy(msg.data.childLock) { "locked" } else { "unlocked" } } } },
        #{ cluster: "ctmGroupConfig", types: ["attributeReport", "readResponse"], convert: |msg, meta| { let result = #{}; if msg.data.groupId != () { result.group_id = msg.data.groupId; } result } },
    ],
    to_zigbee: [
        tz::on_off(),
        // tzLocal.ctm_device_enabled
        #{ key: ["device_enabled"],
           convert_set: |key, value, meta| #{ actions: [zcl::write("genOnOff", 8705, "bool", get_from_lookup(value, [["OFF", 0], ["ON", 1]]))] },
           convert_get: |key, meta| [zcl::read("genOnOff", ["deviceEnabled"])] },
    ],

    extend: [
        custom_cluster("ctmGroupConfig", 65191, #{ "groupId": #{ id: 0, type: 33, manufacturer_code: 4919 } }, #{ manufacturer_code: 4919 }),
        custom_cluster("genOnOff", 6, #{ "deviceMode": #{ id: 8704, type: 32 }, "deviceEnabled": #{ id: 8705, type: 16 }, "childLock": #{ id: 8706, type: 16 }, "currentFlag": #{ id: 20480, type: 32, manufacturer_code: 4919 }, "relayState": #{ id: 20481, type: 16, manufacturer_code: 4919 } }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::read("genOnOff", ["onOff"], #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        zcl::read("genOnOff", ["deviceMode"], #{ endpoint: 1 }),
        zcl::report("genOnOff", "deviceMode", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::read("genOnOff", ["deviceEnabled"], #{ endpoint: 1 }),
        zcl::report("genOnOff", "deviceEnabled", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::read("genOnOff", ["childLock"], #{ endpoint: 1 }),
        zcl::report("genOnOff", "childLock", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::read("ctmGroupConfig", ["groupId"], #{ manufacturer_code: 4919, endpoint: 1 }),
    ],
});
