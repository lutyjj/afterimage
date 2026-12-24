/** The routes that sign people in and keep their access tokens, which eyelet
 * serves under `/manage/auth` beside the management API and outside its
 * generated client. */

export interface Account {
  id: number;
  name: string;
  /** Absent for an account that signs in through the provider. */
  username?: string;
  administrator: boolean;
}

export interface SignInOptions {
  firstAccount: boolean;
  password: boolean;
  oidc: { name: string } | null;
}

export interface AccessToken {
  id: number;
  name: string;
  readOnly: boolean;
  /** Seconds since the Unix epoch, as is `lastUsedAt`. */
  createdAt: number;
  lastUsedAt: number | null;
}

/** A refusal, with the sentence the server gives for it. */
export class AuthError extends Error {
  constructor(
    readonly status: number,
    message: string,
  ) {
    super(message);
    this.name = "AuthError";
  }
}

/** Where a browser starts signing in through the provider. */
export const PROVIDER_PATH = "/manage/auth/oidc";

interface RequestOptions {
  abortSignal?: AbortSignal;
}

async function call(method: string, path: string, body?: object, { abortSignal }: RequestOptions = {}) {
  const response = await fetch(`/manage/auth/${path}`, {
    method,
    headers: body && { "Content-Type": "application/json" },
    body: body && JSON.stringify(body),
    signal: abortSignal,
  });
  if (response.ok) return response;
  const refusal: { message?: string } = await response.json().catch(() => ({}));
  throw new AuthError(response.status, refusal.message ?? `The server answered ${response.status}.`);
}

const answer = async <T>(response: Promise<Response>): Promise<T> => (await response).json();

export const auth = {
  options: () => answer<SignInOptions>(call("GET", "options")),
  account: () => answer<{ account: Account }>(call("GET", "account")),
  createFirstAccount: (account: { name: string; username: string; password: string }) =>
    answer<{ account: Account }>(call("POST", "first-account", account)),
  signIn: (credentials: { username: string; password: string }) =>
    answer<{ account: Account }>(call("POST", "password", credentials)),
  signOut: async () => {
    await call("POST", "sign-out");
  },
  tokens: () => answer<{ tokens: AccessToken[] }>(call("GET", "tokens")),
  createToken: (token: { name: string; readOnly: boolean }, options?: RequestOptions) =>
    answer<{ token: AccessToken; secret: string }>(call("POST", "tokens", token, options)),
  revokeToken: async (id: number, options?: RequestOptions) => {
    await call("DELETE", `tokens/${id}`, undefined, options);
  },
};
