<Query Kind="Program">
  <Namespace>Microsoft.Extensions.Configuration</Namespace>
  <Namespace>System.Text.Json</Namespace>
  <Namespace>System.Text.Json.Nodes</Namespace>
  <Namespace>System.Text.Json.Serialization</Namespace>
  <Namespace>System.Threading.Tasks</Namespace>
  <IncludeAspNet>true</IncludeAspNet>
</Query>

void Main()
{
	var input = new N { A = 0.6 };
	var first = new N
	{
		Connection = new Con
		{
			X = input,
			W = 0.3,
		},
		B = 3,
		ActivationFunc = x => 1/(1 - Math.Pow(Math.E, -x)),
	};
	var output = new N
	{
		Connection = new Con
		{
			X = first,
			W = 0.2,
		},
		B = 1,
		ActivationFunc = x => 1/(1 - Math.Pow(Math.E, -x)),
	};
	
	output.Calculate();
	output.Dump();
	
	$"Output: {output.A}".Dump();
}

class N
{
	public Con Connection;
	public Func<double, double> ActivationFunc;
	public double B;
	public double A;
	
	public void Calculate()
	{
		if (Connection is null) return;
		
		Connection.Calculate();
		
		A = ActivationFunc(Connection.result + B);
	}
}

class Con
{
	public N X;
	public double W;
	public double result;
	
	public void Calculate()
	{
		X.Calculate();
		result = X.A * W;
	}
}
