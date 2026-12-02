import type { Account } from "@afterimage/management-client";
import { useQuery } from "@tanstack/react-query";
import { SignIn as SignInCard, Standalone } from "linen";
import { useNavigate, useSearchParams } from "react-router";

import { accountQuery, client, messageOf, queryClient, signInOptionsQuery } from "../app/client";
import { Wordmark } from "../app/Wordmark";

/** What the sign-in provider's failure, which the server names on the way back, means. */
const providerErrors: Record<string, string> = {
  refused: "The sign-in provider refused the sign-in.",
  unavailable: "The sign-in provider could not be reached. Try again in a moment.",
};

/** Signing in, or creating the first account on a new server. */
export function SignIn() {
  const options = useQuery(signInOptionsQuery);
  const [search] = useSearchParams();
  const providerError = search.get("signInError");
  const navigate = useNavigate();
  const signedIn = ({ account }: { account: Account }) => {
    queryClient.setQueryData(accountQuery.queryKey, account);
    void navigate("/devices");
  };

  return (
    <Standalone wordmark={<Wordmark />} description="A server for TRMNL e-paper displays.">
      <SignInCard
        ways={
          options.data && {
            password: options.data.password,
            firstAccount: options.data.firstAccount,
            provider: options.data.oidc && { name: options.data.oidc.name, href: "/manage/auth/oidc" },
          }
        }
        notice={
          options.isError
            ? messageOf(options.error)
            : providerError && (providerErrors[providerError] ?? "Signing in did not finish. Try again.")
        }
        passwordMinLength={10}
        failureOf={messageOf}
        // Usernames are lowercase; a phone's keyboard may start one with a capital.
        onSignIn={({ username, password }) =>
          client.signIn({ username: username.toLowerCase(), password }).then(signedIn)
        }
        onCreateAccount={(account) =>
          client.createFirstAccount({ ...account, username: account.username.toLowerCase() }).then(signedIn)
        }
      />
    </Standalone>
  );
}
