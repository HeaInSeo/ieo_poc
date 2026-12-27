//! Policy decisions for one review lineage. Callers must persist transitions under
//! the assignment lock and revalidate external evidence before acting on them.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReviewPhase {
    Development,
    Pending,
    Correction,
    Approved,
    Blocked,
    TimedOut,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReviewVerdict {
    Approve,
    Reject,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReviewError {
    WrongPhase,
    WrongCandidate,
    StaleGeneration,
    ReviewLimit,
    InvalidGeneration,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReviewActivity {
    Unclaimed,
    Claimed,
    InProgress,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReviewTimeout {
    Waiting,
    Warning(ReviewActivity),
    ReplacementCandidate(ReviewActivity),
    Blocked(ReviewActivity),
}

// Invalidation moves either timeout to Blocked. Preserve the decision
// made at expiry so replay cannot mistake a final stop for a lost head.
#[derive(Debug, Eq, PartialEq)]
enum Expiry {
    Replaceable,
    Terminal,
}

#[derive(Debug, Eq, PartialEq)]
pub struct ReviewLifecycle {
    phase: ReviewPhase,
    candidate: Option<String>,
    generation: Option<u64>,
    reviews: u8,
    corrections: u8,
    unauthorized_head_change: bool,
    // Per-review fence. Unlike the permanent violation, this is cleared by
    // a fresh review, never by an assignment returning to the original SHA.
    head_departed: bool,
    // A departure discovered before submission retires the assignee,
    // but does not count as a change during review.
    pre_submission_only: bool,
    expiry: Option<Expiry>,
    invalidated_for: Option<String>,
}

impl Default for ReviewLifecycle {
    fn default() -> Self {
        Self {
            phase: ReviewPhase::Development,
            candidate: None,
            generation: None,
            reviews: 0,
            corrections: 0,
            unauthorized_head_change: false,
            head_departed: false,
            pre_submission_only: false,
            expiry: None,
            invalidated_for: None,
        }
    }
}

impl ReviewLifecycle {
    pub(crate) const REVIEW_LIMIT: u8 = 4;
    const CORRECTION_LIMIT: u8 = 3;

    pub fn phase(&self) -> ReviewPhase {
        self.phase
    }

    pub fn developer_push_allowed(&self) -> bool {
        matches!(
            self.phase,
            ReviewPhase::Development | ReviewPhase::Correction
        )
    }

    pub(crate) fn review_delivery_allowed(&self, head: &str, generation: u64) -> bool {
        self.phase == ReviewPhase::Pending
            && !self.head_departed
            && self.candidate.as_deref() == Some(head)
            && self.generation == Some(generation)
    }

    pub fn unauthorized_head_change(&self) -> bool {
        self.unauthorized_head_change
    }

    pub(crate) fn head_departed(&self) -> bool {
        self.head_departed
    }

    // Recovered evidence must not rewrite the original verdict or debit
    // another round. A pre-submit change only fences that generation.
    pub(crate) fn retire_preissued(&mut self) {
        self.head_departed = true;
        self.pre_submission_only = true;
    }

    pub(crate) fn restore_prior_violation(&mut self) {
        self.unauthorized_head_change = true;
    }

    // None means the conditional merge proved a mismatch without
    // returning the replacement SHA. Never invent a candidate for it.
    pub(crate) fn note_development_head(&mut self, head: Option<&str>) -> bool {
        if !matches!(
            self.phase,
            ReviewPhase::Development
                | ReviewPhase::Pending
                | ReviewPhase::Approved
                | ReviewPhase::TimedOut
                | ReviewPhase::Correction
        ) || self.candidate.as_deref() == head
            || (self.head_departed && !self.pre_submission_only)
        {
            return false;
        }
        self.head_departed = true;
        self.pre_submission_only = false;
        // A rejected candidate is no longer current once correction
        // starts on another SHA. That change was explicitly permitted.
        if !self.developer_push_allowed() {
            self.unauthorized_head_change = true;
        }
        true
    }

    pub fn submit(&mut self, head: &str, generation: u64) -> Result<(), ReviewError> {
        if !self.developer_push_allowed() {
            return Err(ReviewError::WrongPhase);
        }
        if self.candidate.as_deref() == Some(head) {
            return Err(ReviewError::WrongCandidate);
        }
        self.start_review(head, generation)
    }

    /// Invalidate the old review even when the new candidate cannot be assigned.
    pub fn observe_head_change(&mut self, head: &str, generation: u64) -> Result<(), ReviewError> {
        self.invalidate_head(head)?;
        self.reassign_invalidated(head, generation)
    }

    pub(crate) fn invalidate_head(&mut self, head: &str) -> Result<(), ReviewError> {
        if self.expiry.is_none()
            && self.invalidated_for.is_none()
            && !matches!(self.phase, ReviewPhase::Pending | ReviewPhase::Approved)
        {
            return Err(ReviewError::WrongPhase);
        }
        if self.invalidated_for.as_deref() == Some(head)
            || (self.candidate.as_deref() == Some(head) && self.expiry == Some(Expiry::Terminal))
        {
            return Err(ReviewError::WrongCandidate);
        }
        if self.candidate.as_deref() == Some(head) && !self.head_departed {
            // Older logs can have submit(A), invalidate(B) without a
            // development_changed event. Only an explicit return to A
            // after a different invalidation proves that missing departure.
            if self.invalidated_for.is_none() {
                return Err(ReviewError::WrongCandidate);
            }
            self.head_departed = true;
        }
        // Further development changes can arrive before the next assignment.
        // Retain the old candidate, its expiry and the review count until a
        // new review starts. G5 can also run between invalidation and reissue.
        self.invalidated_for = Some(head.to_owned());
        if !self.pre_submission_only || self.candidate.as_deref() != Some(head) {
            self.unauthorized_head_change = true;
        }
        self.phase = ReviewPhase::Blocked;
        Ok(())
    }

    pub(crate) fn reassign_invalidated(
        &mut self,
        head: &str,
        generation: u64,
    ) -> Result<(), ReviewError> {
        if self.phase != ReviewPhase::Blocked || !self.invalidated() {
            return Err(ReviewError::WrongPhase);
        }
        if self.candidate.as_deref() == Some(head)
            && (!self.head_departed || self.expiry == Some(Expiry::Terminal))
        {
            return Err(ReviewError::WrongCandidate);
        }
        self.start_review(head, generation)
    }

    // Replay only. The prior coordinator allowed a new candidate after
    // a terminal timeout when an earlier change had marked this PR.
    // Never synthesize an invalidation or grant this to new requests.
    pub(crate) fn restore_reassignment(&mut self, head: &str) -> Result<(), ReviewError> {
        if !self.invalidated()
            && self.timeout_blocks_replacement()
            && self.unauthorized_head_change
            && self.candidate.as_deref() != Some(head)
        {
            self.start_review(head, self.review_round() + 1)
        } else {
            self.reassign_invalidated(head, self.review_round() + 1)
        }
    }

    pub(crate) fn review_round(&self) -> u64 {
        self.reviews.into()
    }

    pub(crate) fn exhausted_review_limit(&self) -> Option<u8> {
        (self.reviews >= Self::REVIEW_LIMIT).then_some(Self::REVIEW_LIMIT)
    }

    pub(crate) fn invalidated(&self) -> bool {
        self.invalidated_for.is_some()
    }

    pub(crate) fn timeout_blocks_replacement(&self) -> bool {
        self.expiry.is_some() && self.phase == ReviewPhase::Blocked
    }

    pub(crate) fn expire(&mut self, head: &str, can_replace: bool) -> Result<(), ReviewError> {
        if self.phase != ReviewPhase::Pending {
            return Err(ReviewError::WrongPhase);
        }
        if self.candidate.as_deref() != Some(head) {
            return Err(ReviewError::WrongCandidate);
        }
        let (expiry, phase) = if can_replace {
            (Expiry::Replaceable, ReviewPhase::TimedOut)
        } else {
            (Expiry::Terminal, ReviewPhase::Blocked)
        };
        self.expiry = Some(expiry);
        self.phase = phase;
        Ok(())
    }

    pub(crate) fn replace_expired(&mut self, head: &str, round: u64) -> Result<(), ReviewError> {
        if self.phase != ReviewPhase::TimedOut || self.head_departed {
            return Err(ReviewError::WrongPhase);
        }
        if self.candidate.as_deref() != Some(head) {
            return Err(ReviewError::WrongCandidate);
        }
        self.start_review(head, round)
    }

    pub fn resolve(
        &mut self,
        head: &str,
        generation: u64,
        verdict: ReviewVerdict,
    ) -> Result<(), ReviewError> {
        if self.generation != Some(generation) {
            return Err(ReviewError::StaleGeneration);
        }
        if self.candidate.as_deref() != Some(head) {
            return Err(ReviewError::WrongCandidate);
        }
        // A newer rejection can withdraw an approval of this same round.
        // Correction and Blocked are terminal for this verdict, so a second
        // event key cannot debit another correction.
        if self.head_departed
            || (self.phase != ReviewPhase::Pending
                && !(self.phase == ReviewPhase::Approved && verdict == ReviewVerdict::Reject))
        {
            return Err(ReviewError::WrongPhase);
        }
        self.phase = match verdict {
            ReviewVerdict::Approve => ReviewPhase::Approved,
            ReviewVerdict::Reject if self.reviews == Self::REVIEW_LIMIT => ReviewPhase::Blocked,
            ReviewVerdict::Reject if self.corrections == Self::CORRECTION_LIMIT => {
                ReviewPhase::Blocked
            }
            ReviewVerdict::Reject => {
                self.corrections += 1;
                ReviewPhase::Correction
            }
        };
        Ok(())
    }

    /// Classify the elapsed time without scheduling or granting write authority.
    /// Policy thresholds are supplied by the caller; a replacement still needs
    /// the prior assignment fenced and the decision committed before dispatch.
    pub fn timeout(
        &self,
        elapsed_seconds: u64,
        warning_seconds: u64,
        limit_seconds: u64,
        activity: ReviewActivity,
        replacement_already_used: bool,
    ) -> Option<ReviewTimeout> {
        if self.phase != ReviewPhase::Pending
            || self.head_departed
            || warning_seconds >= limit_seconds
        {
            return None;
        }
        Some(if elapsed_seconds >= limit_seconds {
            if replacement_already_used || self.reviews >= Self::REVIEW_LIMIT {
                ReviewTimeout::Blocked(activity)
            } else {
                ReviewTimeout::ReplacementCandidate(activity)
            }
        } else if elapsed_seconds >= warning_seconds {
            ReviewTimeout::Warning(activity)
        } else {
            ReviewTimeout::Waiting
        })
    }

    /// A fresh approval alone cannot clear a recorded unauthorized push.
    pub fn approved_head(&self) -> Option<&str> {
        if self.phase == ReviewPhase::Approved
            && !self.head_departed
            && !self.unauthorized_head_change
        {
            self.candidate.as_deref()
        } else {
            None
        }
    }

    fn start_review(&mut self, head: &str, generation: u64) -> Result<(), ReviewError> {
        if self.reviews == Self::REVIEW_LIMIT {
            self.phase = ReviewPhase::Blocked;
            return Err(ReviewError::ReviewLimit);
        }
        if self.generation.is_some_and(|prior| generation <= prior) {
            return Err(ReviewError::InvalidGeneration);
        }
        self.reviews += 1;
        self.head_departed = false;
        self.pre_submission_only = false;
        self.invalidated_for = None;
        self.expiry = None;
        self.candidate = Some(head.to_owned());
        self.generation = Some(generation);
        self.phase = ReviewPhase::Pending;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn correction_reopens_push_then_rechecks_the_new_candidate() {
        let mut state = ReviewLifecycle::default();
        state.submit("a", 0).unwrap();
        assert!(!state.developer_push_allowed());
        state.resolve("a", 0, ReviewVerdict::Reject).unwrap();
        assert!(state.developer_push_allowed());
        state.submit("b", 1).unwrap();
        assert_eq!(
            state.resolve("a", 0, ReviewVerdict::Approve),
            Err(ReviewError::StaleGeneration)
        );
        state.resolve("b", 1, ReviewVerdict::Approve).unwrap();
        assert_eq!(state.approved_head(), Some("b"));
    }

    #[test]
    fn unauthorized_head_change_invalidates_approval_even_without_reassignment() {
        let mut state = ReviewLifecycle::default();
        state.submit("a", 0).unwrap();
        state.resolve("a", 0, ReviewVerdict::Approve).unwrap();
        assert_eq!(
            state.observe_head_change("b", 0),
            Err(ReviewError::InvalidGeneration)
        );
        assert_eq!(state.approved_head(), None);
        assert!(state.unauthorized_head_change());
    }

    #[test]
    fn new_approval_does_not_erase_an_unauthorized_push() {
        let mut state = ReviewLifecycle::default();
        state.submit("a", 0).unwrap();
        state.observe_head_change("b", 1).unwrap();
        state.resolve("b", 1, ReviewVerdict::Approve).unwrap();
        assert_eq!(state.approved_head(), None);
    }

    #[test]
    fn timeout_classifies_boundaries_without_changing_review_state() {
        let mut state = ReviewLifecycle::default();
        state.submit("a", 0).unwrap();
        for activity in [
            ReviewActivity::Unclaimed,
            ReviewActivity::Claimed,
            ReviewActivity::InProgress,
        ] {
            assert_eq!(
                state.timeout(1799, 1800, 3600, activity, false),
                Some(ReviewTimeout::Waiting)
            );
            assert_eq!(
                state.timeout(1800, 1800, 3600, activity, false),
                Some(ReviewTimeout::Warning(activity))
            );
            assert_eq!(
                state.timeout(3599, 1800, 3600, activity, false),
                Some(ReviewTimeout::Warning(activity))
            );
            assert_eq!(
                state.timeout(3600, 1800, 3600, activity, false),
                Some(ReviewTimeout::ReplacementCandidate(activity))
            );
            assert_eq!(
                state.timeout(3600, 1800, 3600, activity, true),
                Some(ReviewTimeout::Blocked(activity))
            );
        }
        assert_eq!(state.phase(), ReviewPhase::Pending);
        assert_eq!(state.approved_head(), None);
    }

    #[test]
    fn replacement_timeout_survives_invalidation_until_a_new_review_starts() {
        let mut state = ReviewLifecycle::default();
        state.submit("a", 1).unwrap();
        state.expire("a", true).unwrap();
        assert!(!state.timeout_blocks_replacement());
        state.replace_expired("a", 2).unwrap();
        state.expire("a", false).unwrap();
        assert!(state.timeout_blocks_replacement());
        state.invalidate_head("b").unwrap();
        assert!(state.timeout_blocks_replacement());
        assert_eq!(
            state.reassign_invalidated("a", 3),
            Err(ReviewError::WrongCandidate)
        );
        state.reassign_invalidated("b", 3).unwrap();
        assert!(!state.timeout_blocks_replacement());
        assert_eq!(state.review_round(), 3);
    }

    #[test]
    fn fourth_rejection_blocks_further_correction() {
        let mut state = ReviewLifecycle::default();
        for generation in 0..4 {
            let candidate = generation.to_string();
            state.submit(&candidate, generation).unwrap();
            state
                .resolve(&candidate, generation, ReviewVerdict::Reject)
                .unwrap();
        }
        assert_eq!(state.phase(), ReviewPhase::Blocked);
        assert!(!state.developer_push_allowed());
        assert_eq!(state.submit("extra", 4), Err(ReviewError::WrongPhase));
    }
}
