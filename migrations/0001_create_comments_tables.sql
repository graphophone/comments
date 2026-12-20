CREATE TABLE IF NOT EXISTS comments (
    id BIGSERIAL PRIMARY KEY,
    commenter_id BIGINT NOT NULL,
    track_id BIGINT NOT NULL,
    content TEXT NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS comment_likes (
    comment_id BIGINT REFERENCES comments (id) ON DELETE CASCADE,
    user_id BIGINT NOT NULL,
    UNIQUE (user_id, comment_id)
);

CREATE INDEX idx_comments_track_id
ON comments (track_id, id);

CREATE INDEX idx_comments_commenter_id
ON comments (commenter_id, id);

CREATE INDEX idx_comment_likes_comment_id
ON comment_likes (comment_id);
