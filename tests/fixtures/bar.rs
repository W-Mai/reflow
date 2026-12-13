reflow::song! {
    Song("", bpm: 104, beats: 4, gap: 8, direction: Right) {
        Bar(C, Major) {
            Column(id: 1) {
                Row(id: 2, grow: 4) {
                    Note(D3, Bell, id: 3, grow: 2, gain: 88)
                    Column(id: 4) {
                        Note(A3, Pluck, id: 5, gain: 66)
                        Note(F4, Glass, id: 6, gain: 83)
                    }
                    Row(id: 7, grow: 2) {
                        Note(C4, Reed, id: 8, gain: 68)
                        Column(id: 9) {
                            Note(E4, Glass, id: 10, gain: 79)
                            Note(A4, Pluck, id: 11, gain: 56)
                        }
                    }
                    Note(A3, Bell, id: 12, gain: 62)
                }
                Row(id: 13) {
                    Note(Bb1, Kick, id: 14, gain: 75)
                    Rest(Eb6, Hat, id: 15, gain: 75)
                    Note(D3, Snare, id: 16, gain: 75)
                    Note(C6, Hat, id: 17, gain: 75)
                    Note(Bb1, Kick, id: 18, gain: 75)
                    Rest(Eb6, Hat, id: 19, gain: 75)
                    Note(D3, Snare, id: 20, gain: 75)
                    Note(Eb6, Hat, id: 21, gain: 75)
                }
            }
        }
    }
}
