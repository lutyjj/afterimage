import "./app/app.css";

import { QueryClientProvider } from "@tanstack/react-query";
import { ACCESS_ENGLISH, ENGLISH, LinenProvider, ToastProvider, type Words } from "linen";
import { reactRouter } from "linen/react-router";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { RouterProvider } from "react-router/dom";

import { queryClient } from "./app/client";
import { router } from "./app/router";

const root = document.getElementById("root");
if (!root) {
  throw new Error("index.html has no #root element");
}

/** linen's words, saying what the first account and each token's reach mean here.
 * No token may create or revoke a token or sign out, whatever its reach (`service.smithy`). */
const WORDS: Words = {
  ...ENGLISH,
  access: {
    ...ACCESS_ENGLISH,
    firstAccountAbout:
      "This server has no accounts yet. The first one signs in with a password; later ones come from the sign-in provider, when the server has one.",
    readOnlyMeans: "It can read devices, screens and playlists, and change nothing.",
    fullAccessMeans: "It acts as you, except that no token can create or revoke a token or sign out.",
  },
};

createRoot(root).render(
  <StrictMode>
    <QueryClientProvider client={queryClient}>
      <LinenProvider words={WORDS} navigation={reactRouter}>
        <ToastProvider>
          <RouterProvider router={router} />
        </ToastProvider>
      </LinenProvider>
    </QueryClientProvider>
  </StrictMode>,
);
