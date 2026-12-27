// easyiot ZB-TTS01 — TTS Converter for Simplified Chinese GB2312 encoded text
// Port of the zigbee-herdsman-converters definition (src/devices/easyiot.ts, "ZB-TTS01").

import "local";

// tzLocal.easyiot_tts_send_command: [0xfd, length (BE, the text + 2), 0x01, 0x01, the text in GB2312]
fn tz_send_tts() {
    #{ key: ["send_tts"],
       convert_set: |key, value, meta| {
           if !js_truthy(value) { throw "There is no text to send"; }
           let text = buffer::from_gb2312(js_string(value));
           let length = buffer::alloc(2);
           length.write_uint16_be(text.len() + 2, 0);
           let frame = [0xfd] + length + [0x01, 0x01];
           frame += text;
           [local::tunnel(0, frame)]
       } }
}

device(#{
    fingerprint: [
        #{ model_id: "ZB-TTS01", manufacturer_name: "easyiot" },
    ],
    model: "ZB-TTS01",
    vendor: "easyiot",
    description: "TTS Converter for Simplified Chinese GB2312 encoded text",

    exposes: [
        e::text("last_received_status", access::STATE).with_description("status"),
        e::text("send_tts", access::SET).with_description("Please enter text"),
    ],

    from_zigbee: [local::fz_tunnel_hex("last_received_status")],
    to_zigbee: [tz_send_tts()],
});
