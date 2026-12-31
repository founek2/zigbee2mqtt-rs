# ASH

ASH carries EZSP frames over a serial line and repairs what the line breaks. The host is one end, the
stick (the "NCP") the other. The `zigbee-ash` crate implements both; the simulator runs it in the role
of the NCP, and EZSP starts where it ends ([ezsp.md](ezsp.md)).

Source: [UART Gateway Protocol Reference](https://docs.silabs.com/zigbee/9.0.0/uart-gateway-protocol-reference/) (UG101).

## Frames

```
control (1) | data (0 to 128) | CRC (2, high byte first) | 0x7E
```

| Frame | Control byte | Data | Sent by |
|---|---|---|---|
| DATA | `0 fff r aaa` | an EZSP frame, 3 to 128 bytes | both |
| ACK | `100 x n aaa` | none | both |
| NAK | `101 x n aaa` | none | both |
| RST | `0xC0` | none | host |
| RSTACK | `0xC1` | version (2), reset code | NCP |
| ERROR | `0xC2` | version (2), error code | NCP |

`fff` is the number of the frame, `aaa` the number of the next frame expected from the other side, `r`
marks a retransmission and `n` asks the NCP to hold back callbacks. `x` is reserved.

* The CRC is CRC-CCITT (polynomial 0x1021, start 0xFFFF) over the control byte and the data.
* The data of a DATA frame is XORed with a fixed pseudo-random sequence, which starts anew in every
  frame with 0x42. The next byte is the last one shifted right, XORed with 0xB8 if the bit shifted out
  was 1: 42, 21, A8, 54, 2A.
* Six byte values are reserved, so inside a frame they are sent as 0x7D and the value XOR 0x20:

| Value | Meaning |
|---|---|
| 0x7E | end of a frame |
| 0x7D | the next byte is escaped |
| 0x1A | cancel: drop the bytes since the last 0x7E |
| 0x18 | substitute: a byte was damaged, drop the whole frame |
| 0x11, 0x13 | XON and XOFF, ignored by the NCP |

Example: RST is `1A C0 38 BC 7E`, with a cancel byte in front to clear the line.

## Starting

The host sends RST. The NCP restarts and answers RSTACK with the code 0x0B (software reset). Both sides
then count their frames from 0. For the simulator this is the moment the stick's volatile state is lost
(see [ezsp.md](ezsp.md#after-a-reset)).

## Acknowledging

* Frames are numbered 0 to 7, so a sender has to stop after a few unacknowledged ones.
* An acknowledgement confirms every frame before its number. The NCP may put it on a DATA frame; the host
  sends an ACK.
* A frame out of order or with a wrong CRC is answered with one NAK. The sender repeats everything from
  the oldest unacknowledged frame on.
* Without an acknowledgement the sender repeats the frame. The wait follows the measured times and
  doubles with every timeout.
* After several timeouts in a row the NCP has failed: it sends ERROR with the code 0x51 and answers
  everything but RST with ERROR.

The simulator has a smaller window and shorter waits than the document, so a broken line shows sooner:

| | Document | Simulator |
|---|---|---|
| Unacknowledged frames | 5 | 3 |
| First wait for an acknowledgement | 1.6 s | 0.8 s |
| Shortest and longest wait | 0.4 s, 3.2 s | 0.4 s, 2.4 s |
| Delay of a separate ACK | 20 ms | none |
| After 4 timeouts | ERROR | silent until the next RST |

## When the NCP fails

An NCP may reset on its own (a watchdog, an assert, a power dip). It then sends RSTACK with the reason as
its reset code (0x03 watchdog, 0x06 assert, ..) although the host sent no RST, and has forgotten the
connection and the negotiated EZSP version. An NCP that failed sends ERROR with the reason. Either way it
waits for the host's RST before it takes data again. `NcpFault::Reset` and `NcpFault::Error` send these
frames, preceded by a CANCEL byte so that they never join a frame the line is in the middle of.
`NcpFault::Hang` is an NCP whose firmware hangs while the line stays open: what the host writes is lost,
and nothing comes back.
