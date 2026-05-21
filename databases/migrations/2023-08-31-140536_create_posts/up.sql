CREATE TABLE posts
(
    id        UUID PRIMARY KEY NOT NULL,
    title     VARCHAR NOT NULL,
    body      TEXT    NOT NULL,
    published BOOLEAN NOT NULL DEFAULT FALSE
);
