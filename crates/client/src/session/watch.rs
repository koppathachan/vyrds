use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

use tokio_stream::Stream;

use super::Session;
use super::error::SessionError;
use crate::table::{Phase, Snapshot};
use crate::transport::{LinkError, ViewStream};

type Opening = Pin<Box<dyn Future<Output = Result<ViewStream, LinkError>> + Send>>;

enum Stage {
    Opening(Opening),
    Following(ViewStream),
    Over,
}

/// The game as it changes: the session's snapshot each time the server
/// sends a view, the present one first.
///
/// The stream ends after the snapshot of an ended game. A failure of the
/// link, or a view that cannot be used, is given as one error item, and
/// the stream ends after it; a new watch starts again from the present.
pub struct Watch {
    session: Session,
    stage: Stage,
}

impl Watch {
    pub(super) fn new(session: Session, opening: Opening) -> Watch {
        Watch {
            session,
            stage: Stage::Opening(opening),
        }
    }
}

impl fmt::Debug for Watch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let stage = match self.stage {
            Stage::Opening(_) => "opening",
            Stage::Following(_) => "following",
            Stage::Over => "over",
        };
        f.debug_struct("Watch")
            .field("stage", &stage)
            .finish_non_exhaustive()
    }
}

impl Stream for Watch {
    type Item = Result<Snapshot, SessionError>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        loop {
            let sent = match &mut this.stage {
                Stage::Over => return Poll::Ready(None),
                Stage::Opening(opening) => match opening.as_mut().poll(cx) {
                    Poll::Pending => return Poll::Pending,
                    Poll::Ready(Ok(views)) => {
                        this.stage = Stage::Following(views);
                        continue;
                    }
                    Poll::Ready(Err(error)) => Some(Err(SessionError::from(error))),
                },
                Stage::Following(views) => match views.as_mut().poll_next(cx) {
                    Poll::Pending => return Poll::Pending,
                    Poll::Ready(None) => None,
                    Poll::Ready(Some(Err(error))) => Some(Err(SessionError::from(error))),
                    Poll::Ready(Some(Ok(answer))) => Some(this.session.adopt(answer.view.as_ref())),
                },
            };
            let goes_on = matches!(&sent, Some(Ok(snapshot)) if snapshot.phase != Phase::Ended);
            if !goes_on {
                this.stage = Stage::Over;
            }
            return Poll::Ready(sent);
        }
    }
}
