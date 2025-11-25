import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { PdaCpiExample } from "../target/types/pda_cpi_example";
import { ProgramB } from "../target/types/program_b";

describe("pda-cpi-example", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  const program_a = anchor.workspace.pdaCpiExample as Program<PdaCpiExample>;
  const program_b = anchor.workspace.programB as Program<ProgramB>;

  let signer = anchor.web3.Keypair.generate();

  it("Is initialized!", async () => {
    let [pda_address,bump] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from('secret'), signer.publicKey.toBuffer()],
      program_a.programId,
    )

    await airdrop(program_a.provider.connection, pda_address, 5000_000_000_000);


    const tx = await program_a.methods.initialize().accounts({
      pdaAccount: pda_address,
      signer: signer.publicKey,
      systemProgram: anchor.web3.SystemProgram.programId,
      programB: program_b.programId,
    }).signers([
      signer
    ]).rpc();
    console.log("Your transaction signature", tx);
  });
});

export async function airdrop(
  connection: any,
  address: any,
  amount: number = 1_000_000_000,
){
  await connection.confirmTransaction(
    await connection.requestAirdrop(address, amount),
    'confirmed'
  )
}