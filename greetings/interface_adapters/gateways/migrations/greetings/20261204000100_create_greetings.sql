CREATE TABLE greetings (
    id BIGINT PRIMARY KEY CHECK (id >= 0),
    message TEXT NOT NULL
);
