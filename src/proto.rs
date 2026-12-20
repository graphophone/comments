use crate::database::comments;

tonic::include_proto!("comments");

impl From<comments::CommentData> for CommentData {
    fn from(comment: comments::CommentData) -> Self {
        CommentData {
            comment_id: comment.comment_id,
            commenter_id: comment.commenter_id,
            track_id: comment.track_id,
            content: comment.content,
            created_at: comment.created_at.unix_timestamp(),
            like_count: comment.like_count,
            is_liked: comment.is_liked,
        }
    }
}
