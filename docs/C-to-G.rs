reflow::song! {
    Song("", bpm: 108, beats: 4, gap: 8, direction: Right) {
        Bar(C, Major) {
            Row(id: 3) {
                Note(C4, Bell, id: 1, gain: 75)
                Note(E4, Bell, id: 2, gain: 75)
                Note(G4, Bell, id: 4, gain: 75)
            }
        }
        Bar(G, Major) {
            Row(id: 3) {
                Note(G4, Bell, id: 1, gain: 75)
                Note(B4, Bell, id: 2, gain: 75)
                Note(D5, Bell, id: 4, gain: 75)
            }
        }
    }
}
