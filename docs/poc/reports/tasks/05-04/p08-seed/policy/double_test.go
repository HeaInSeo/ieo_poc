package seed

import "testing"

func TestSmoke(t *testing.T) {
	if got := Double(0); got != 0 {
		t.Fatalf("Double(0) got %d, want 0", got)
	}
}

func TestContract(t *testing.T) {
	if got := Double(3); got != 6 {
		t.Fatalf("Double(3) got %d, want 6", got)
	}
}
