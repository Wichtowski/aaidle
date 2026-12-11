const date = "2026-12-11";
const challenge = {
  id: "2c8d3858-8e24-4ad0-b1d3-7d231af19a58",
  date,
  difficulty: "normal",
  expiresAt: "2026-12-12T00:00:00Z",
};

// Daily puzzle content changes independently of a release
const games = {
  "Fixed Classic": {
    path: "classic/llm/normal",
    ready: '[role="combobox"]',
    payload: {
      challenge: { ...challenge, mode: "classic:llm:normal" },
      columns: ["provider", "release"],
      models: [
        {
          id: "example",
          name: "Example model",
          providerName: "Example",
          familyName: null,
          aliases: [],
        },
      ],
      globalCompletionCount: 0,
    },
  },
  "Fixed Emoji": {
    path: "emoji/normal",
    ready: ".emoji__clues",
    payload: {
      challenge: {
        ...challenge,
        mode: "emoji:normal",
        clues: ["💡", "💬", "🤖"].map((value) => ({ type: "emoji", value })),
        maximumClues: 3,
      },
      entities: [{ id: "example", name: "Example idea", aliases: [], entityKind: "concept" }],
      globalCompletionCount: 0,
    },
  },
  "Fixed Timeline": {
    path: "timeline/normal",
    ready: ".timeline-tray__cards",
    payload: {
      challenge,
      slots: [
        {
          position: 0,
          anchor: {
            id: "early",
            name: "Early model",
            itemKind: "model",
            releaseDate: "2018-01-01",
          },
        },
        { position: 1, anchor: null },
        { position: 2, anchor: null },
        {
          position: 3,
          anchor: {
            id: "recent",
            name: "Recent model",
            itemKind: "model",
            releaseDate: "2025-01-01",
          },
        },
      ],
      movableModels: [
        { id: "a", name: "Example model A", itemKind: "model" },
        { id: "b", name: "Example model B", itemKind: "model" },
      ],
      progress: { solved: false, attemptLimit: null, attemptsRemaining: null, latestAttempt: null },
    },
  },
};

module.exports = { date, games };
