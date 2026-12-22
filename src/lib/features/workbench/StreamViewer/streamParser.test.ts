import { describe, expect, it } from "vitest";
import { StreamParser, MAX_EVENT_CHARS, MAX_EVENTS, MAX_TEXT_CHARS } from "./streamParser";

describe("StreamParser", () => {
  it("parses OpenAI-compatible SSE chunks across boundaries", () => {
    const parser = new StreamParser();

    // Chunk 1: partial event
    const r1 = parser.pushChunk({
      index: 0,
      text: 'data: {"choices":[{"delta":{"content":"Hello"}}]}\n',
      elapsedMs: 25,
      bytes: 52,
    });
    expect(r1.newEvents.length).toBe(0);
    expect(r1.newText).toBe("");

    // Chunk 2: finishes event 1 and starts event 2
    const r2 = parser.pushChunk({
      index: 1,
      text: '\ndata: {"choices":[{"delta":{"content":" world"}}]}\n\n',
      elapsedMs: 50,
      bytes: 54,
    });
    expect(r2.newEvents.length).toBe(2);
    expect(r2.newText).toBe("Hello world");
    expect(r2.metrics.ttftMs).toBe(50);
    expect(parser.getAccumulatedText()).toBe("Hello world");
  });

  it("parses Anthropic Claude content_block_delta events", () => {
    const parser = new StreamParser();
    const chunk = {
      index: 0,
      text: 'event: content_block_delta\ndata: {"type":"content_block_delta","delta":{"type":"text_delta","text":"Claude response"}}\n\n',
      elapsedMs: 120,
      bytes: 110,
    };
    const r = parser.pushChunk(chunk);
    expect(r.newEvents.length).toBe(1);
    expect(r.newEvents[0].eventType).toBe("content_block_delta");
    expect(r.newText).toBe("Claude response");
  });

  it("parses Google Gemini streaming candidate parts", () => {
    const parser = new StreamParser();
    const chunk = {
      index: 0,
      text: 'data: {"candidates":[{"content":{"parts":[{"text":"Gemini response"}]}}]}\n\n',
      elapsedMs: 80,
      bytes: 75,
    };
    const r = parser.pushChunk(chunk);
    expect(r.newEvents.length).toBe(1);
    expect(r.newText).toBe("Gemini response");
  });

  it("ignores SSE comments and handles [DONE]", () => {
    const parser = new StreamParser();
    const r1 = parser.pushChunk({
      index: 0,
      text: ": ping keepalive\n\ndata: [DONE]\n\n",
      elapsedMs: 100,
      bytes: 32,
    });
    expect(r1.newEvents.length).toBe(1);
    expect(r1.newEvents[0].data).toBe("[DONE]");
    expect(r1.newText).toBe("");
  });

  it("does not treat normal JSON REST responses as SSE streams", () => {
    const parser = new StreamParser();
    const r1 = parser.pushChunk({
      index: 0,
      text: '{"id": 123, "name": "Standard JSON API Response", "items": [1, 2, 3]}',
      elapsedMs: 40,
      bytes: 70,
    });
    expect(r1.isSse).toBe(false);
    expect(r1.newEvents.length).toBe(0);
    expect(r1.newText).toBe("");
    expect(parser.getAccumulatedText()).toBe("");
  });
});

const chunk = (text: string) => ({ text, bytes: text.length, index: 0, elapsedMs: 100 });

describe("bounded stream previews", () => {
  it("limits a burst of small events and stops retaining input until reset", () => {
    const parser = new StreamParser();
    const result = parser.pushChunk(chunk("data: a\n\n".repeat(MAX_EVENTS + 5)));
    expect(result.newEvents).toHaveLength(MAX_EVENTS);
    expect(result.truncated).toBe(true);
    expect(parser.pushChunk(chunk("data: more\n\n")).newEvents).toHaveLength(0);
    parser.reset();
    expect(parser.pushChunk(chunk("data: fresh\n\n")).newText).toBe("fresh");
  });
  it("bounds partial frames and complete oversized frames", () => {
    for (const suffix of ["", "\n\n"]) {
      const parser = new StreamParser();
      parser.pushChunk(chunk("data: "));
      const result = parser.pushChunk(chunk("x".repeat(MAX_EVENT_CHARS) + suffix));
      expect(result.truncated).toBe(true);
      expect(result.newEvents).toHaveLength(0);
    }
  });
  it("bounds accumulated text independently of event count", () => {
    const parser = new StreamParser();
    const result = parser.pushChunk(chunk(("data: " + "x".repeat(100000) + "\n\n").repeat(3)));
    expect(result.truncated).toBe(true);
    expect(parser.getAccumulatedText().length).toBe(MAX_TEXT_CHARS);
  });
  it("honors the backend cutoff without discarding completed events", () => {
    const parser = new StreamParser();
    parser.pushChunk(chunk("data: hello\n\n"));
    const result = parser.pushChunk({ ...chunk(""), truncated: true });
    expect(result.truncated).toBe(true);
    expect(result.metrics.eventCount).toBe(1);
    expect(parser.getAccumulatedText()).toBe("hello");
  });
});
