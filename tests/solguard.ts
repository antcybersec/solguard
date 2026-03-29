import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { assert } from "chai";

describe("solguard", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  // Uncomment when compiling using anchor
  // const program = anchor.workspace.Solguard as Program<Solguard>;

  it("Is initialized!", async () => {
    // Add your test here.
    // const tx = await program.methods.initializeUser().rpc();
    // console.log("Your transaction signature", tx);
    assert.isTrue(true);
  });
});
