## MIDI range

To ensure harmonic balance, the note range is restricted to C3–C6 (MIDI 48–84) to avoid extreme low or high pitches.

## Client-Server protocol

For communication both the server and the client send and accept two messages. First contains length of the main message. The main message consits of a set of fields delimited by the '|' character:

1. Kind of the message body (Text/Vector in char representation can be 'T' or 'F')
2. Scale of the generated composition (in char representation - 'J' stands for Major and 'N' stands for Minor)
3. Root note in MIDI format (unsigned one-byte number)
4. Beats Per Minute (unsigned one-byte number)
5. The weight of the decay of probability with distance from the root note (Less weight - more probability; type - 32 bits float)
6. Seed for random generator (unsigned 8-byte number)
7. Length of the generated composition (unsigned 8-byte number)
8. Length of the body (unsigned 8-byte number)
9. Body of the message (Text/Array of float numbers represents a wave)

First message number uses Big-Endian byte order, other numbers in the second message - encoded with UTF-8. 
