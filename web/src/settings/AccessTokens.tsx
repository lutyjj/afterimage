import type { AccessToken as Token } from "@afterimage/management-client";
import { useQuery } from "@tanstack/react-query";
import { type AccessToken, AccessTokens as TokensCard, Card, CardBody, CardHead, CopyValue, Field } from "linen";

import { client, messageOf, queryClient } from "../app/client";
import { ACT_SECONDS, within } from "../app/deadline";
import { tokensQuery } from "./queries";

/** A token as linen draws it: a token with a scope reads only. */
function drawn(token: Token): AccessToken {
  return {
    id: token.id,
    name: token.name,
    readOnly: token.scope === "read_only",
    createdAt: token.createdAt,
    lastUsedAt: token.lastUsedAt,
  };
}

const refresh = () => queryClient.invalidateQueries({ queryKey: tokensQuery.queryKey });

/** The personal access tokens scripts and agents act with, and how an agent
 * connects over MCP with one. */
export function AccessTokens() {
  const tokens = useQuery(tokensQuery);
  return (
    <>
      <TokensCard
        tokens={tokens.data?.map(drawn)}
        notice={tokens.isError && messageOf(tokens.error)}
        failureOf={messageOf}
        onCreate={async ({ name, readOnly }) => {
          const created = await within(ACT_SECONDS, (options) =>
            client.createAccessToken({ name, scope: readOnly ? "read_only" : undefined }, options),
          );
          void refresh();
          return { token: drawn(created.token), secret: created.secret };
        }}
        onRevoke={(token) =>
          within(ACT_SECONDS, (options) => client.revokeAccessToken({ tokenId: Number(token.id) }, options)).then(
            refresh,
          )
        }
      />
      <Agents />
    </>
  );
}

/** How an agent reaches the MCP endpoint: its address, and the token in its
 * `Authorization` header. */
function Agents() {
  const endpoint = `${window.location.origin}/mcp`;
  const command = `claude mcp add --transport http afterimage ${endpoint} --header "Authorization: Bearer <token>"`;
  return (
    <Card>
      <CardHead
        title="Agents"
        description="An agent that speaks MCP connects over streamable HTTP with a token, and writes screens, previews them and arranges playlists through the same API as this page."
      />
      <CardBody>
        <Field label="Address">
          <CopyValue label="MCP address" value={endpoint} />
        </Field>
        <Field
          label="Claude Code"
          hint="Put a token in place of <token>. A read-only token gives an agent everything to read and nothing to change."
        >
          <CopyValue label="Claude Code command" value={command} />
        </Field>
      </CardBody>
    </Card>
  );
}
